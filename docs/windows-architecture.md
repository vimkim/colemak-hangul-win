# Windows 아키텍처 및 호환성 노트

Colemak Hangul Win이 Windows 11에서 64비트/32비트 앱, 레거시 Win32 입력 컨트롤, OS 전역 단축키(`Win+Shift+S` 등), 비밀번호 입력칸(`ES_PASSWORD`)을 모두 다루는 방식을 정리한 기술 문서입니다.

- 저장소: [vimkim/colemak-hangul-win](https://github.com/vimkim/colemak-hangul-win)
- 배열 명세 SSOT: [`spec/colemakp.json`](../spec/colemakp.json) (`v1.0.0`, ANSI-104 47키)

## 1. 이중 아키텍처 TSF 등록 (x64 + 32비트 WOW64)

카카오톡 PC 버전 같은 32비트(WOW64) Windows 앱은 64비트 TSF DLL을 로드할 수 없으며, 32비트 `WOW6432Node` 레지스트리에 등록된 `i686` COM 인프로세스 서버만 읽습니다 (`#5`, `v0.3.0`).

- **설치 경로**:
  - x64 (`x86_64-pc-windows-msvc`): `C:\Program Files\ColemakHangulWin\<variant>.dll` → `C:\Windows\System32\regsvr32.exe`
  - x86/WOW64 (`i686-pc-windows-msvc`): `C:\Program Files\ColemakHangulWin\x86\<variant>.dll` → `C:\Windows\SysWOW64\regsvr32.exe`
- **COM 진입점**: `rustc`는 두 타깃 모두에서 아래 5개 함수를 장식 없이 export합니다 (별도 `.def` 파일 불필요).
  - `DllCanUnloadNow`, `DllGetClassObject`, `DllMain`, `DllRegisterServer`, `DllUnregisterServer`
- **선택적 제외**: `install.ps1` / `install-release.ps1`은 기본적으로 x64와 x86을 함께 설치합니다. 64비트만 설치하려면 `-SkipWow64`를 넘깁니다.
- **릴리즈 자산 이름**: GitHub Releases에서는 파일명 충돌을 피하기 위해 x86 DLL을 `<stem>-x86.dll`로 올리고, 설치 시 `x86\<stem>.dll`로 복사해 등록합니다.

## 2. CUAS / RichEdit / 레거시 Win32 Edit 한글 조합 호환성

최신 UWP/Chromium 앱과 달리, 카카오톡 채팅방·로그인 이메일 입력칸 같은 RichEdit/CUAS/Win32 Edit 호스트는 TSF 선택 영역 플래그와 동기 편집 세션 반환값, `Space` 처리 순서에 민감합니다 (`#6`, `v0.4.0`).

### 2.1 조합 중 `fInterimChar` 선택 영역 및 조합 표시(밑줄/블록)

[`crates/colemak-hangul-win-tsf/src/edit_session.rs`](../crates/colemak-hangul-win-tsf/src/edit_session.rs)에서 조합 상태에 따라 선택 영역을 구분합니다.

- **조합 중(`composing = Some(_)`)**: `set_interim_selection`이 조합 범위를 접지 않고 복제한 뒤 `TF_SELECTIONSTYLE { ase: TF_AE_NONE, fInterimChar: true.into() }`를 설정합니다. 이로써 CUAS 호스트가 현재 글자를 확정 전 조합 문자로 인식해 종성(받침) 결합이 끊기지 않습니다.
- **확정/해제(`composing = None`)**: `set_caret_end`가 범위를 복제한 뒤 `Collapse(TF_ANCHOR_END)`와 `fInterimChar: false`로 캐럿을 조합 끝으로 이동합니다.

[`crates/colemak-hangul-win-tsf/src/display_attr.rs`](../crates/colemak-hangul-win-tsf/src/display_attr.rs)는 `ITfDisplayAttributeProvider`(`TF_LS_DOT` 점선 밑줄)를 구현하고 조합 범위에 `GUID_PROP_ATTRIBUTE`를 함께 적용합니다. 다만 호스트마다 조합 표시 방식이 다릅니다.

- **Chromium 기반 앱(VS Code, Chrome 등)**: 조합 밑줄을 렌더링합니다.
- **RichEdit 호스트(Windows 11 메모장 등)**: `fInterimChar: true`를 우선 처리해 점선 밑줄 대신 한국어식 임시 문자 네모 블록/박스 형태로 표시할 수 있습니다(Microsoft 기본 한국어 IME와 동일한 동작).

**설계 결정**: `fInterimChar`를 끄면 카카오톡 등 32비트 CUAS 호스트에서 종성(받침) 조합이 깨지며, `Notepad.exe` 같은 프로세스 이름별 예외 분기는 다른 RichEdit/레거시 Win32 앱의 회귀 위험과 유지보수 비용을 키웁니다. 따라서 모든 호스트에서 `fInterimChar: true`를 유지해 카카오톡/CUAS 호환성을 우선합니다.

### 2.2 `Ok(TF_E_SYNCHRONOUS)` 비동기 재시도

일부 호스트는 `ITfContext::RequestEditSession(..., TF_ES_SYNC | TF_ES_READWRITE)` 호출 시 `Err`가 아니라 `Ok(TF_E_SYNCHRONOUS)` HRESULT를 반환합니다. [`crates/colemak-hangul-win-tsf/src/text_service.rs`](../crates/colemak-hangul-win-tsf/src/text_service.rs)의 `request_edit_session`은 아래 두 경우 모두 `TF_ES_ASYNC | TF_ES_READWRITE`로 재시도합니다.

- `Ok(hr) if hr == TF_E_SYNCHRONOUS`
- `Err(e) if e.code() == TF_E_SYNCHRONOUS`

### 2.3 조합 중 `Space` 원자적 커밋 및 `colemakp` 한글 모드 13키 Shift 반전

클래식 Win32 Edit 컨트롤(예: 카카오톡 로그인 이메일 입력칸)은 `Space`를 TSF 외부로 흘리면 한글 음절 확정 전에 `WM_CHAR(' ')`를 먼저 처리해 공백이 한글 앞에 끼어듭니다. [`crates/colemak-hangul-win-core/src/engine.rs`](../crates/colemak-hangul-win-core/src/engine.rs)는 조합 중(`self.hangul.is_composing()`)일 때 `SC_SPACE`(`0x39`)를 소비해 **조합 중인 한글 + `' '`** 를 하나의 편집 세션으로 함께 커밋합니다 (`Win+Space`, `Ctrl+Space`, `Alt+Space` 조합은 그대로 통과).

또한 `colemakp` 변형(`Profile::Colemakp`)에서는 영문/한글 모드 간 숫자·기호 일관성을 맞추기 위해, 비-자모 키 중 `mapping.colemakp != mapping.colemak`인 13개 키(`` `1234567890 `` + `[ ]`)에 `colemakp` Shift 반전을 적용합니다 (`v0.5.0`). `;`(`Semicolon`) 등 나머지 문장부호는 표준 QWERTY 기호를 유지하고, 비-`p` `colemak` 변형은 숫자·괄호 반전을 적용하지 않습니다.

## 3. 단축키 계층과 커널 한국어 기본 레이아웃 (`LayerDriver KOR`)

Windows 11에서 단축키는 처리 계층이 둘로 나뉩니다.

### 3.1 앱 내부 `Ctrl+*` / `Alt+*` 단축키

[`crates/colemak-hangul-win-tsf/src/shortcut_hook.rs`](../crates/colemak-hangul-win-tsf/src/shortcut_hook.rs)는 스레드 로컬 `WH_GETMESSAGE` 훅으로 `Ctrl+*`, `Alt+*` 키 메시지를 Colemak/Colemakp 가상 키(`VK_*`)와 스캔코드로 재매핑합니다.

- `Right Alt`(`VK_RMENU`)는 한영 전환 전용이므로 조합 판정에서 제외합니다.
- `msg.wParam`이 기대하는 QWERTY 가상 키와 일치할 때만 치환하므로, 아래 커널 기본 레이아웃이 이미 Colemak으로 동작할 때도 이중 치환이나 `VK_PROCESSKEY`(`0xE5`) 간섭이 생기지 않습니다.

### 3.2 `Win+Shift+S` / `Win+*` 전역 단축키와 비밀번호 입력칸이 QWERTY로 남는 이유

Windows 11에서 한국어 TSF IME(`type=1`)가 활성화되면 `ctfmon.exe`는 `SubstituteLayout` 레지스트리 값과 `HKCU\Keyboard Layout\Substitutes`를 무시하고, 스레드의 기본 HKL을 항상 `0x04120412`로 고정합니다 (`HKCU\Software\Microsoft\CTF\Assemblies\0x00000412\{34745C63-B2F0-4784-8B67-5E12C8701A31}\KeyboardLayout = 0x04120412`).

`0x04120412`는 다음 경로로 실제 키보드 테이블을 로드합니다.

1. `C:\Windows\System32\KBDKOR.DLL` (한국어 스텁 드라이버)
2. `HKLM\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters\LayerDriver KOR`
3. 기본값 `kbd103.dll` (물리 QWERTY)

따라서 커널(`win32k`)이 직접 가로채는 `Win+Shift+S`, `Win+E` 같은 OS 전역 단축키와 보안상 TSF를 끄고 기본 HKL로 떨어지는 비밀번호 입력칸(`ES_PASSWORD`)은 모두 `kbd103.dll`을 타게 됩니다.

### 3.3 `kbd103` / `kbd101a` / `kbd101b` 호환 네이티브 KBD DLL (`kbd/`)

옵트인 옵션(`-InstallBaseLayout`, `#7`, `v0.4.0`)은 `LayerDriver KOR`을 [`spec/colemakp.json`](../spec/colemakp.json)에서 생성한 네이티브 DLL로 교체합니다. 상주 프로세스 없이 OS 전역 단축키와 비밀번호 입력칸을 커널 레벨에서 처리하며, 기본값 `-BaseLayoutType auto`가 `OriginalLayerDriverKOR` → `LayerDriver KOR` → `OverrideKeyboardSubtype` 순으로 `kbd103.dll` / `kbd101a.dll` / `kbd101b.dll` ABI를 자동 감지해 한/영·한자 키(`E0 0x1D`, `E0 0x38`) 매핑을 보존합니다.

- **생성기 / 빌드 / 검증**: [`kbd/generate_kbd.py`](../kbd/generate_kbd.py), [`kbd/build_kbd.ps1`](../kbd/build_kbd.ps1), [`kbd/verify_kbd.py`](../kbd/verify_kbd.py)
- **링커 플래그**: `/DLL /NOENTRY /SUBSYSTEM:NATIVE /RELEASE /DEBUG:NONE /MERGE:.edata=.data /MERGE:.rdata=.data /MERGE:.text=.data /SECTION:.data,ER`
- **4종 x 3레이아웃 타입(`""`, `_101a`, `_101b`) x (x64 + wow64) = 24개 DLL**:
  - `colemakp_kr_kbd{,_101a,_101b}.dll` (`Colemakp Hangul`용)
  - `colemak_kr_kbd{,_101a,_101b}.dll` (`Colemak Hangul`용)
  - `colemakp_caps_kr_kbd{,_101a,_101b}.dll` (`Colemakp Hangul (Caps->Bksp)`용)
  - `colemak_caps_kr_kbd{,_101a,_101b}.dll` (`Colemak Hangul (Caps->Bksp)`용)
- **레이아웃 타입별 ABI 일치 항목**:
  - 공통: `KbdLayerDescriptor` export (`KBD_VERSION = 1`, `fLocaleFlags = 0x00010000`, `AltGr` 비활성, `bMaxVSCtoVK = 128`, `dwType = 8`), `E0 0xF1 = 0x0519` (한자), `E0 0xF2 = 0x0515` (한영), `KbdNlsLayerDescriptor` (`OEMIdentifier = 0`, `LayoutInformation = 0`, `NumOfVkToF = 1`, `NumOfMouseVKey = 0`, `pVkToF[0].Vk = 0xBB`, `NLSFEProc[4] = { 3, 23 }`)
  - `103` (`kbd103.dll`, 기본 접미사 없음): `dwSubType = 6`, `E0 0x1D = 0x01A3` (`VK_RCONTROL`), `E0 0x38 = 0x01A5` (`VK_RMENU`)
  - `101a` (`kbd101a.dll`, `_101a`): `dwSubType = 0`, `E0 0x1D = 0x0519` (한자), `E0 0x38 = 0x0515` (한영)
  - `101b` (`kbd101b.dll`, `_101b`, SharpKeys `Right Alt -> Right Ctrl` 환경 포함): `dwSubType = 4`, `E0 0x1D = 0x0515` (한영), `E0 0x38 = 0x0519` (한자)
- **백업 및 자동 복원**:
  - 설치 시 기존 `LayerDriver KOR` 값이 `colemak*_kr_kbd.dll`이 아니면 `HKLM:\SOFTWARE\ColemakHangulWin\OriginalLayerDriverKOR`에 백업합니다 (비어 있으면 기본값 `kbd103.dll`).
  - 설치 시 `HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\00000412\Layout File`이 `KBDKOR.DLL`이 아니면(예: 과거 `colemakp.dll` 덮어쓰기) `Original0412LayoutFile`에 백업 후 `KBDKOR.DLL`로 복원해 `LayerDriver KOR` 우회 및 AltGr 가상 `VK_LCONTROL` 주입을 방지합니다.
  - `scripts/uninstall.ps1` 실행 시 현재 `LayerDriver KOR`이 제거 대상 DLL이면 백업값으로 복원하고 백업 키를 정리합니다.
  - 이전 `a0010412` 대체 레이아웃 실험 흔적이 남아 있으면 설치/제거 시 함께 정리합니다.
- **주의사항**:
  - 커널이 세션 시작 시 `0x04120412` 드라이버를 로드하므로 **적용 및 복구에는 재부팅(또는 로그아웃 후 재로그인) 1회**가 필요합니다.
  - 한국어(`0x04120412`) 기본 레이아웃 자체가 바뀌므로 Microsoft 기본 한글 IME로 잠시 전환해도 영문/단축키는 Colemak 배열을 따릅니다.
  - Windows 대규모 기능 업데이트가 `LayerDriver KOR`을 `kbd103.dll`로 초기화하면 `-InstallBaseLayout`을 다시 실행해 적용합니다.
  - **긴급 복구**(관리자 PowerShell에서 실행 후 재부팅):
    ```powershell
    Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' -Name 'LayerDriver KOR' -Value 'kbd103.dll'
    ```

## 4. 로컬 빌드, 검증 및 트러블슈팅

### 요구 사항

- Rust **MSRV `1.88+`** (`let` chains 사용; `i686-pc-windows-msvc` 타깃 포함)
  ```powershell
  rustup target add i686-pc-windows-msvc
  ```
- 커널 KBD DLL 빌드/검증 시: Visual Studio Build Tools(C/C++ x64 & x86 도구) + Python 3.10+

### 검증 명령

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
cargo build --release --target i686-pc-windows-msvc -p colemakp-capslock-unmapped -p colemak-capslock-unmapped -p colemakp-capslock-to-backspace -p colemak-capslock-to-backspace

python kbd/generate_kbd.py --check
pwsh -NoLogo -NoProfile -File kbd/build_kbd.ps1
python kbd/verify_kbd.py
```

### 상태 확인 및 유령 레이아웃 정리

```powershell
pwsh -NoLogo -NoProfile -File scripts/ime-prune.ps1 -Status
```

- 구 `ColemakKRW`(`v0.1.0`) 디렉터리나 업데이트 전 잠긴 `*.old.*` DLL 파일은 실행 중인 앱이 내려간 뒤(재부팅 후) 삭제할 수 있습니다.
- LG Gram 등 한국어 노트북에서 `Right Alt`(한/영) 전환이 동작하지 않을 때의 점검 순서(`00000412\Layout File`, SharpKeys `Scancode Map`, `101a`/`101b` ABI)는 [`docs/troubleshooting-right-alt.md`](./troubleshooting-right-alt.md)를 참고하세요.
- 영문 전용 글로벌 레이아웃(`en-US`, 한영 전환 없음)이 필요하다면 자매 저장소 [vimkim/colemakp](https://github.com/vimkim/colemakp)를 참고하세요.
