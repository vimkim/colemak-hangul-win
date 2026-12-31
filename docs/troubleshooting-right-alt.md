# Right Alt(한/영) 전환 트러블슈팅 (LG Gram 및 한국어 노트북)

Colemak Hangul Win 설치 후 영문(Colemak / Colemakp) 입력은 되는데 `Right Alt` / `한/영` 키로 한영 전환이 되지 않을 때의 진단 순서와 해결 방법입니다. LG Gram(`16ZD90S-GX5VK`, [#8](https://github.com/vimkim/colemak-hangul-win/issues/8), [#9](https://github.com/vimkim/colemak-hangul-win/issues/9), `v0.5.1`) 실측 사례를 기준으로 정리했습니다.

- 아키텍처 개요: [`docs/windows-architecture.md`](./windows-architecture.md)
- 관련 릴리스: [`v0.5.1`](https://github.com/vimkim/colemak-hangul-win/releases/tag/v0.5.1) (`103` / `101a` / `101b` KBD DLL 자동 감지 + `00000412\Layout File` 가드)

## 1. 증상

- `Colemakp Hangul` (또는 `Colemak Hangul`)에서 영문 입력은 정상 동작함.
- Windows Terminal, Chrome 등 전체 앱에서 `Right Alt`(한/영) 키를 눌러도 한글로 전환되지 않음.
- 작업 표시줄의 `A` 아이콘을 마우스로 클릭했을 때 `가`로 전환되는지, 또는 `Microsoft IME`가 선택되어 있는지도 함께 확인합니다.

## 2. 한 번에 상태 점검

PowerShell에서 아래 명령을 실행하면 현재 Windows의 `0x04120412` 라우팅과 `Scancode Map`, 실제 로드된 키보드 드라이버 타입을 한 번에 확인할 수 있습니다.

```powershell
Write-Output "=== 00000412 Layout File ==="
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\00000412' | Select-Object 'Layout File'

Write-Output "=== i8042prt Parameters ==="
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' |
  Select-Object 'LayerDriver KOR', OverrideKeyboardIdentifier, OverrideKeyboardType, OverrideKeyboardSubtype

Write-Output "=== ColemakHangulWin Backup ==="
Get-ItemProperty 'HKLM:\SOFTWARE\ColemakHangulWin' -ErrorAction SilentlyContinue |
  Select-Object OriginalLayerDriverKOR, Original0412LayoutFile

Write-Output "=== Scancode Map ==="
$sm = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layout' -ErrorAction SilentlyContinue).'Scancode Map'
if ($sm) { ($sm | ForEach-Object { $_.ToString('X2') }) -join ' ' } else { '(none)' }

Write-Output "=== Loaded KeyboardType / SubType ==="
python -c "import ctypes; u=ctypes.windll.user32; print('KeyboardType:', u.GetKeyboardType(0), 'SubType:', u.GetKeyboardType(1))"

Write-Output "=== IME Status ==="
pwsh -NoLogo -NoProfile -File scripts/ime-prune.ps1 -Status
```

정상 기준값:

- `00000412\Layout File` = **`KBDKOR.DLL`**
- `KeyboardType` = **`8`** (`34668816` 같은 큰 숫자가 나오면 커스텀 MSKLC DLL이 `00000412`를 가로채고 있음)
- `KeyboardSubType`: `0` (`kbd101a` / `*_101a.dll`), `4` (`kbd101b` / `*_101b.dll`), `6` (`kbd103` / 기본 `*_kr_kbd.dll`)

## 3. 실시간 키 이벤트 캡처 (`WH_KEYBOARD_LL` + `RAWINPUT`)

다른 PC나 키보드에서 증상이 재현될 때, 실제로 어떤 스캔코드와 가상 키(VK), 장치 경로가 들어오는지 [`scripts/capture-keys.py`](../scripts/capture-keys.py)로 확인할 수 있습니다(표준 라이브러리 `ctypes`만 사용하므로 관리자 권한이나 추가 패키지가 필요 없습니다).

```powershell
# 기본 15초 캡처
python scripts/capture-keys.py --seconds 15

# Ctrl+C로 종료할 때까지 캡처 / 전체 장치 경로 출력
python scripts/capture-keys.py --seconds 0 --full-device
```

캡처가 시작되면 문제가 되는 `Right Alt` / `한/영` 키(필요하면 외장 키보드와 노트북 내장 키보드를 차례로)를 2~3번 눌러 아래 표와 비교합니다.

### 캡처 결과 판별표

| 상태 / 원인 | `RAWINPUT` (`RAW`) | `WH_KEYBOARD_LL` (`LL`) | 해석 / 조치 |
| --- | --- | --- | --- |
| 정상 (`101a`, 내장/외장 공통) | `MakeCode=0x0038 Flags=0x0002 VKey=0x0015 Msg=0x0100` | `Msg=0x0100 vk=0x15 scan=0x0038 flags=0x01` | `E0 0x38`이 `VK_HANGUL (0x15)` / `WM_KEYDOWN`으로 정상 변환됨 |
| 전용 한/영 키 (`103/106` 키보드) | `MakeCode=0x0072` 또는 `0x00F2` → `VKey=0x0015` | `vk=0x15` | `103` / `101a` / `101b` 모두 동작 |
| AltGr 가상 Ctrl 주입 (**원인 1**) | — | `vk=0xA2 scan=0x021D` 직후 `vk=0xA5 scan=0x0038 C=1(L=1,R=0)` | `00000412\Layout File`이 커스텀 MSKLC DLL로 덮여 있음 → `KBDKOR.DLL` 복원 |
| SharpKeys `E038 → E01D` + `103` 충돌 (**원인 2**) | `MakeCode=0x0038 Flags=0x0002` | `vk=0xA3 scan=0x001D` (`VK_RCONTROL`) | `Scancode Map` 매핑과 `kbd103` ABI 불일치 → SharpKeys 핵 제거 또는 `101b` 사용 |
| `kbd103`에서 `E0 0x38 → VK_RMENU` (`#9`, **원인 3**) | `MakeCode=0x0038 Flags=0x0002 VKey=0x0012 Msg=0x0104` | `Msg=0x0104 vk=0xA5 scan=0x0038 flags=0x21` (가상 `VK_LCONTROL` 없음) | `WM_SYSKEYDOWN` 경로에서 미전환 → `101a` 전환 권장 |

### 내장 PS/2 (`ACPI`) vs 외장 USB (`HID`) 키보드 실측 비교

LG Gram(`16ZD90S-GX5VK`)에 `colemakp_kr_kbd_101a.dll`을 적용한 상태에서 내장 키보드와 외장 USB 키보드를 함께 캡처한 결과, 두 장치가 완전히 동일한 이벤트를 발생시켰습니다.

| 장치 | `Dev` 경로 | `RAW` | `LL` |
| --- | --- | --- | --- |
| 외장 USB 키보드 | `\\?\HID#VID_FFFE&PID_004B&MI_02&Col04#9&3782d70&0&0003` | `MakeCode=0x0038 Flags=0x0002 VKey=0x0015 Msg=0x0100` | `Msg=0x0100 vk=0x15 scan=0x0038 flags=0x01 hkl=0x04120412` |
| 노트북 내장 키보드 | `\\?\ACPI#MSFT0001#4&edd0aa9&0` | `MakeCode=0x0038 Flags=0x0002 VKey=0x0015 Msg=0x0100` | `Msg=0x0100 vk=0x15 scan=0x0038 flags=0x01 hkl=0x04120412` |

다른 PC에서 디버깅할 때 참고할 점:

- 많은 ANSI 104 / 커스텀 외장 키보드는 전용 한/영 스캔코드(`0x72` / `0xF2`)가 아니라 물리적으로 `E0 0x38`(`Right Alt`)을 보냅니다.
- Windows는 현재 `0x04120412`에 연결된 `LayerDriver KOR`을 내장 PS/2(`ACPI`)와 외장 USB(`HID`) 키보드 양쪽에 동일하게 적용하므로, `101a`로 맞추면 두 키보드에서 한영 전환 동작이 일치합니다.
- `101a` 구성(`colemak*_kr_kbd_101a.dll` + `engine.rs`)에서도 한국어 103/106키 전용 한/영 키(`0x72` / `E0 0xF2`)는 그대로 동작합니다. 다만 물리적 오른쪽 Ctrl(`E0 0x1D`)은 내장·외장 키보드 모두 `VK_HANJA (0x19)`로 매핑됩니다.

## 4. 원인별 진단 및 해결

### 원인 1: `00000412\Layout File`이 커스텀 DLL(예: 구 `colemakp.dll`)로 덮어씌워진 경우

- **증상 / 증거**:
  - `00000412\Layout File`이 `KBDKOR.DLL`이 아니라 `colemakp.dll` 등으로 설정됨.
  - `GetKeyboardType(0)`이 `8`이 아니라 `34668816` 등으로 반환됨.
  - `WH_KEYBOARD_LL` 캡처에서 매 `Right Alt` 입력 직전에 가상 `VK_LCONTROL` (`scan=0x021D`)이 주입됨:
    ```text
    LL   Msg=0x0104 vk=0xA2 scan=0x021D flags=0x20 ...
    LL   Msg=0x0104 vk=0xA5 scan=0x0038 flags=0x21 S=0 C=1(L=1,R=0) ...
    ```
- **원인**:
  - `00000412\Layout File`이 `KBDKOR.DLL`이 아니면 Windows가 `KBDKOR.DLL`과 `LayerDriver KOR`을 완전히 우회하고 해당 DLL을 직접 로드합니다.
  - 구 MSKLC 커스텀 DLL에 `KLLF_ALTGR = 1` (`fLocaleFlags = 0x00010001`)이 켜져 있으면 `win32k`가 `Right Alt`를 AltGr(`LCtrl + RAlt`)로 해석해 `mods.ctrl == true`가 되고, `colemak-hangul-win`은 안전을 위해 (`!mods.ctrl`) 한영 전환을 무시합니다.
- **해결**:
  1. `00000412\Layout File`을 `KBDKOR.DLL`로 복원합니다 (`v0.5.1+`의 `install.ps1` / `install-release.ps1 -InstallBaseLayout`은 이 값을 자동 감지해 `Original0412LayoutFile`에 백업 후 복원합니다).
     ```powershell
     Set-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\00000412' -Name 'Layout File' -Value 'KBDKOR.DLL' -Type String
     ```
  2. 구 MSKLC `colemakp.dll`이 더 이상 필요 없다면, `en-US` 입력 방법을 기본 `0409:00000409`로 바꾸고 `HKCU:\Keyboard Layout\Substitutes\00000409`를 삭제한 뒤 해당 MSI를 제거합니다.
  3. **로그아웃 후 재로그인 또는 재부팅 1회**.

### 원인 2: SharpKeys `Scancode Map` (`Right Alt → Right Ctrl`) + `kbd101b.dll` 불일치 (`#8`)

- **증상 / 증거**:
  - `Scancode Map`에 `1D E0 38 E0` (`0xE038E01D`, `Right Alt → Right Ctrl`)이 들어 있음.
  - `OverrideKeyboardIdentifier = PCAT_101BKEY` (`OverrideKeyboardSubtype = 4`, 원본 `LayerDriver KOR = kbd101b.dll`).
  - `colemakp_kr_kbd.dll` (`kbd103.dll` ABI) 적용 후 `Right Alt`를 누르면 `RAWINPUT`은 `MakeCode=0x0038 Flags=0x0002`인데 `WH_KEYBOARD_LL`에서는 `vk=0xA3 scan=0x001D flags=0x01` (`VK_RCONTROL`)으로 들어옴.
- **원인**:
  - `kbd101b.dll` (`dwSubType = 4`)에서는 `E0 0x1D`가 `0x0515` (`VK_HANGUL`)이지만, `kbd103.dll` (`dwSubType = 6`)에서는 `E0 0x1D`가 `0x01A3` (`VK_RCONTROL`)입니다.
  - 예전 한영키 전환용 핵으로 `Right Alt → Right Ctrl`을 걸어 둔 상태에서 `kbd103`용 DLL을 덮어쓰면 `Right Alt`가 `VK_RCONTROL`이 됩니다.
- **해결 A (권장: SharpKeys 핵 제거)**:
  - `Scancode Map`에서 `E038 → E01D` 항목만 제거하고(`CapsLock → Left Ctrl` 등 다른 매핑은 유지), 아래 **원인 3**의 `101a` 구성으로 전환한 뒤 **재부팅 1회**.
  - 예: `CapsLock (0x003A) → Left Ctrl (0x001D)`만 남기는 20바이트 `Scancode Map`:
    ```powershell
    $bytes = [byte[]]@(
      0x00,0x00,0x00,0x00,
      0x00,0x00,0x00,0x00,
      0x02,0x00,0x00,0x00,
      0x1D,0x00,0x3A,0x00,
      0x00,0x00,0x00,0x00
    )
    Set-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layout' -Name 'Scancode Map' -Value $bytes -Type Binary
    ```
- **해결 B (SharpKeys 매핑 유지)**:
  - `v0.5.1+`에서 `-InstallBaseLayout`을 실행하면 `OriginalLayerDriverKOR` → `LayerDriver KOR` → `OverrideKeyboardSubtype` 순으로 자동 감지해 `*_101b.dll`을 설치합니다(`-BaseLayoutType 101b`로 명시 가능). 적용 후 **로그아웃 후 재로그인 또는 재부팅 1회**.

### 원인 3: 한국어 101키/노트북 물리 `Right Alt (E0 0x38)`와 `kbd103.dll` (`WM_SYSKEYDOWN`) 불일치 ([#9](https://github.com/vimkim/colemak-hangul-win/issues/9))

- **증상 / 증거**:
  - `00000412\Layout File = KBDKOR.DLL`, `KeyboardType = 8`, `KeyboardSubType = 6`, `Scancode Map`에도 `E038 → E01D`가 없음.
  - `WH_KEYBOARD_LL` 캡처에서 가상 `VK_LCONTROL` 없이 깔끔하게 `LL Msg=0x0104 vk=0xA5 scan=0x0038 flags=0x21` (`WM_SYSKEYDOWN`, `VK_RMENU`)만 들어옴.
  - 그래도 Windows Terminal, Chrome 등 전체 앱에서 한영 전환이 되지 않음.
- **원인**:
  - LG Gram(`16ZD90S-GX5VK`) 등 많은 한국어 노트북 내장 PS/2 키보드는 전용 103키 한영 스캔코드(`0xF2`) 대신 표준 확장 `Right Alt` (`E0 0x38`)를 전송합니다.
  - `colemakp_kr_kbd.dll` (`kbd103.dll` ABI, `dwSubType = 6`)은 `E0 0x38`을 `VK_RMENU (0xA5)` / `WM_SYSKEYDOWN (0x0104)`로 매핑하므로, 호스트의 `WM_SYSKEYDOWN` 처리나 Microsoft 기본 한글 IME에서 한영 전환이 동작하지 않을 수 있습니다.
- **해결 (LG Gram 권장 최종 구성: `101a` ABI)**:
  1. `101a` 변형 KBD DLL을 설치합니다 (`E0 0x38 → 0x0515 VK_HANGUL` / `WM_KEYDOWN`, `E0 0x1D → 0x0519 VK_HANJA`, `dwSubType = 0`).
     ```powershell
     $env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
     $env:COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE = "101a"
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```
  2. 관리자 PowerShell에서 `i8042prt` 메타데이터와 백업값도 `101a`로 맞춥니다.
     ```powershell
     $i8042 = 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters'
     Set-ItemProperty -LiteralPath $i8042 -Name 'OverrideKeyboardIdentifier' -Value 'PCAT_101AKEY' -Type String
     Set-ItemProperty -LiteralPath $i8042 -Name 'OverrideKeyboardType' -Value 8 -Type DWord
     Set-ItemProperty -LiteralPath $i8042 -Name 'OverrideKeyboardSubtype' -Value 0 -Type DWord
     Set-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\ColemakHangulWin' -Name 'OriginalLayerDriverKOR' -Value 'kbd101a.dll' -Type String
     ```
  3. **재부팅 1회** 후 `Colemakp Hangul`과 `Microsoft IME` 양쪽 모두에서 `Right Alt`가 `VK_HANGUL (0x15)`으로 동작하는지 확인합니다.

### 참고: LG Gram 전용 드라이버 / LG Smart Assistant 영향 여부

LG Gram(`16ZD90S-GX5VK`) 실측 결과, 별도의 LG 커널 키보드 필터 드라이버는 존재하지 않으며(`UpperFilters = {kbdclass}`, `LowerFilters` 비어 있음), `LG Smart Assistant`(`LGHotkeyExtension.exe`)의 `HKCU:\SOFTWARE\LGE\LG Smart Assistant\KeyboardSetting`도 `LGHotkeyExtension_Guide` / `NumLockOSD` 같은 OSD·백라이트·Fn Lock 설정만 담당하고 한영·Alt·Ctrl 키를 재매핑하지 않습니다. 따라서 위 1~3번의 Windows 레지스트리 및 KBD ABI 정렬만으로 해결됩니다.

## 5. 변경 사항별 반영 시점

| 변경 항목 | 필요한 작업 |
| --- | --- |
| `HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layout\Scancode Map` | **재부팅 1회** |
| `i8042prt\Parameters\OverrideKeyboardIdentifier` / `OverrideKeyboardSubtype` | **재부팅 1회** |
| `i8042prt\Parameters\LayerDriver KOR` | **로그아웃 후 재로그인 또는 재부팅 1회** |
| `Keyboard Layouts\00000412\Layout File` | **로그아웃 후 재로그인 또는 재부팅 1회** |
| TSF DLL 교체 (`C:\Program Files\ColemakHangulWin\...`) | 새 앱 실행(잠긴 파일은 재부팅 후 교체/정리) |
