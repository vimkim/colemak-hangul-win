#!/usr/bin/env python3
"""Capture live WH_KEYBOARD_LL and RAWINPUT keyboard events on Windows.

Pure Python stdlib (no admin rights or third-party packages required).
Useful for diagnosing Right Alt / Hangul key mismatches across built-in
PS/2 keyboards, external USB HID keyboards, SharpKeys remaps, and custom
KBD DLLs.
"""

from __future__ import annotations

import argparse
import sys
import time


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Capture Windows WH_KEYBOARD_LL and RAWINPUT (WM_INPUT) keyboard events "
            "with device names, modifier state, and foreground HKL."
        )
    )
    parser.add_argument(
        "--seconds",
        type=float,
        default=15.0,
        help="Capture duration in seconds (default: 15.0; 0 runs until Ctrl+C).",
    )
    parser.add_argument(
        "--full-device",
        action="store_true",
        help="Print the full raw device path instead of shortening to 3 '#'-delimited segments.",
    )
    args = parser.parse_args()
    if args.seconds < 0:
        parser.error("--seconds must be >= 0")
    return args


def main() -> int:
    args = parse_args()

    if sys.platform != "win32":
        print("Error: capture-keys.py requires Windows (win32).", file=sys.stderr)
        return 1

    import ctypes
    from ctypes import wintypes

    user32 = ctypes.windll.user32
    kernel32 = ctypes.windll.kernel32

    WPARAM = ctypes.c_size_t
    LPARAM = ctypes.c_ssize_t
    LRESULT = ctypes.c_ssize_t
    HANDLE = ctypes.c_void_p
    HWND = ctypes.c_void_p

    PTR_MASK = (1 << (ctypes.sizeof(ctypes.c_void_p) * 8)) - 1
    HWND_MESSAGE = HANDLE(-3 & PTR_MASK)

    WH_KEYBOARD_LL = 13
    WM_INPUT = 0x00FF
    WM_TIMER = 0x0113
    RID_INPUT = 0x10000003
    RIDI_DEVICENAME = 0x20000007
    RIDEV_INPUTSINK = 0x00000100
    RIM_TYPEKEYBOARD = 1

    VK_SHIFT = 0x10
    VK_MENU = 0x12
    VK_LCONTROL = 0xA2
    VK_RCONTROL = 0xA3

    class KBDLLHOOKSTRUCT(ctypes.Structure):
        _fields_ = [
            ("vkCode", wintypes.DWORD),
            ("scanCode", wintypes.DWORD),
            ("flags", wintypes.DWORD),
            ("time", wintypes.DWORD),
            ("dwExtraInfo", ctypes.c_size_t),
        ]

    class RAWINPUTDEVICE(ctypes.Structure):
        _fields_ = [
            ("usUsagePage", wintypes.USHORT),
            ("usUsage", wintypes.USHORT),
            ("dwFlags", wintypes.DWORD),
            ("hwndTarget", HWND),
        ]

    class RAWINPUTHEADER(ctypes.Structure):
        _fields_ = [
            ("dwType", wintypes.DWORD),
            ("dwSize", wintypes.DWORD),
            ("hDevice", HANDLE),
            ("wParam", WPARAM),
        ]

    class RAWKEYBOARD(ctypes.Structure):
        _fields_ = [
            ("MakeCode", wintypes.USHORT),
            ("Flags", wintypes.USHORT),
            ("Reserved", wintypes.USHORT),
            ("VKey", wintypes.USHORT),
            ("Message", wintypes.UINT),
            ("ExtraInformation", wintypes.ULONG),
        ]

    class RAWINPUT_KB(ctypes.Structure):
        _fields_ = [
            ("header", RAWINPUTHEADER),
            ("keyboard", RAWKEYBOARD),
        ]

    WNDPROC = ctypes.WINFUNCTYPE(LRESULT, HWND, wintypes.UINT, WPARAM, LPARAM)
    HOOKPROC = ctypes.WINFUNCTYPE(LRESULT, ctypes.c_int, WPARAM, LPARAM)

    class WNDCLASSEXW(ctypes.Structure):
        _fields_ = [
            ("cbSize", wintypes.UINT),
            ("style", wintypes.UINT),
            ("lpfnWndProc", WNDPROC),
            ("cbClsExtra", ctypes.c_int),
            ("cbWndExtra", ctypes.c_int),
            ("hInstance", HANDLE),
            ("hIcon", HANDLE),
            ("hCursor", HANDLE),
            ("hbrBackground", HANDLE),
            ("lpszMenuName", wintypes.LPCWSTR),
            ("lpszClassName", wintypes.LPCWSTR),
            ("hIconSm", HANDLE),
        ]

    user32.DefWindowProcW.argtypes = [HWND, wintypes.UINT, WPARAM, LPARAM]
    user32.DefWindowProcW.restype = LRESULT
    user32.CallNextHookEx.argtypes = [HANDLE, ctypes.c_int, WPARAM, LPARAM]
    user32.CallNextHookEx.restype = LRESULT
    user32.SetWindowsHookExW.argtypes = [ctypes.c_int, HOOKPROC, HANDLE, wintypes.DWORD]
    user32.SetWindowsHookExW.restype = HANDLE
    user32.UnhookWindowsHookEx.argtypes = [HANDLE]
    user32.UnhookWindowsHookEx.restype = wintypes.BOOL
    user32.RegisterClassExW.argtypes = [ctypes.POINTER(WNDCLASSEXW)]
    user32.RegisterClassExW.restype = wintypes.ATOM
    user32.CreateWindowExW.argtypes = [
        wintypes.DWORD,
        wintypes.LPCWSTR,
        wintypes.LPCWSTR,
        wintypes.DWORD,
        ctypes.c_int,
        ctypes.c_int,
        ctypes.c_int,
        ctypes.c_int,
        HWND,
        HANDLE,
        HANDLE,
        ctypes.c_void_p,
    ]
    user32.CreateWindowExW.restype = HWND
    user32.DestroyWindow.argtypes = [HWND]
    user32.DestroyWindow.restype = wintypes.BOOL
    user32.RegisterRawInputDevices.argtypes = [
        ctypes.POINTER(RAWINPUTDEVICE),
        wintypes.UINT,
        wintypes.UINT,
    ]
    user32.RegisterRawInputDevices.restype = wintypes.BOOL
    user32.GetRawInputData.argtypes = [
        HANDLE,
        wintypes.UINT,
        ctypes.c_void_p,
        ctypes.POINTER(wintypes.UINT),
        wintypes.UINT,
    ]
    user32.GetRawInputData.restype = wintypes.UINT
    user32.GetRawInputDeviceInfoW.argtypes = [
        HANDLE,
        wintypes.UINT,
        ctypes.c_void_p,
        ctypes.POINTER(wintypes.UINT),
    ]
    user32.GetRawInputDeviceInfoW.restype = wintypes.UINT
    user32.SetTimer.argtypes = [HWND, ctypes.c_size_t, wintypes.UINT, ctypes.c_void_p]
    user32.SetTimer.restype = ctypes.c_size_t
    user32.GetForegroundWindow.argtypes = []
    user32.GetForegroundWindow.restype = HWND
    user32.GetWindowThreadProcessId.argtypes = [HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.GetKeyboardLayout.argtypes = [wintypes.DWORD]
    user32.GetKeyboardLayout.restype = HANDLE
    user32.GetAsyncKeyState.argtypes = [ctypes.c_int]
    user32.GetAsyncKeyState.restype = ctypes.c_short
    user32.GetMessageW.argtypes = [ctypes.POINTER(wintypes.MSG), HWND, wintypes.UINT, wintypes.UINT]
    user32.GetMessageW.restype = wintypes.BOOL
    user32.TranslateMessage.argtypes = [ctypes.POINTER(wintypes.MSG)]
    user32.TranslateMessage.restype = wintypes.BOOL
    user32.DispatchMessageW.argtypes = [ctypes.POINTER(wintypes.MSG)]
    user32.DispatchMessageW.restype = LRESULT
    user32.PostQuitMessage.argtypes = [ctypes.c_int]
    user32.PostQuitMessage.restype = None
    kernel32.GetModuleHandleW.argtypes = [wintypes.LPCWSTR]
    kernel32.GetModuleHandleW.restype = HANDLE

    dev_cache: dict[int, str] = {}

    def get_dev_name(hdev: int | None) -> str:
        if not hdev:
            return "SYNTHETIC"
        cached = dev_cache.get(hdev)
        if cached is not None:
            return cached
        sz = wintypes.UINT(0)
        user32.GetRawInputDeviceInfoW(HANDLE(hdev), RIDI_DEVICENAME, None, ctypes.byref(sz))
        if sz.value == 0:
            name = f"hdev=0x{hdev:x}"
        else:
            buf = ctypes.create_unicode_buffer(sz.value)
            res = user32.GetRawInputDeviceInfoW(HANDLE(hdev), RIDI_DEVICENAME, buf, ctypes.byref(sz))
            if res == 0xFFFFFFFF:
                name = f"hdev=0x{hdev:x}"
            else:
                raw = buf.value
                if args.full_device:
                    name = raw
                else:
                    parts = raw.split("#")
                    name = "#".join(parts[:3]) if len(parts) >= 3 else raw
        dev_cache[hdev] = name
        return name

    def get_fg_hkl() -> int:
        hwnd_fg = user32.GetForegroundWindow()
        tid = user32.GetWindowThreadProcessId(hwnd_fg, None)
        hkl = user32.GetKeyboardLayout(tid)
        return (hkl or 0) & 0xFFFFFFFF

    def get_mod_snapshot() -> str:
        s = 1 if (user32.GetAsyncKeyState(VK_SHIFT) & 0x8000) else 0
        lc = 1 if (user32.GetAsyncKeyState(VK_LCONTROL) & 0x8000) else 0
        rc = 1 if (user32.GetAsyncKeyState(VK_RCONTROL) & 0x8000) else 0
        c = 1 if (lc or rc) else 0
        a = 1 if (user32.GetAsyncKeyState(VK_MENU) & 0x8000) else 0
        return f"S={s} C={c}(L={lc},R={rc}) A={a}"

    t0 = time.monotonic()

    def ll_cb(n_code: int, w_param: int, l_param: int) -> int:
        if n_code >= 0:
            kb = ctypes.cast(l_param, ctypes.POINTER(KBDLLHOOKSTRUCT)).contents
            dt = time.monotonic() - t0
            print(
                f"{dt:6.3f}s LL  Msg=0x{w_param:04X} vk=0x{kb.vkCode:02X} scan=0x{kb.scanCode:04X} "
                f"flags=0x{kb.flags:02X} {get_mod_snapshot()} hkl=0x{get_fg_hkl():08X}",
                flush=True,
            )
        return user32.CallNextHookEx(None, n_code, w_param, l_param)

    def wnd_proc(hwnd_arg: int | None, msg: int, w_param: int, l_param: int) -> int:
        if msg == WM_INPUT:
            sz = wintypes.UINT(0)
            hdr_sz = ctypes.sizeof(RAWINPUTHEADER)
            user32.GetRawInputData(HANDLE(l_param), RID_INPUT, None, ctypes.byref(sz), hdr_sz)
            if sz.value >= ctypes.sizeof(RAWINPUT_KB):
                buf = (ctypes.c_byte * sz.value)()
                got = user32.GetRawInputData(
                    HANDLE(l_param), RID_INPUT, buf, ctypes.byref(sz), hdr_sz
                )
                if got != 0xFFFFFFFF:
                    ri = ctypes.cast(buf, ctypes.POINTER(RAWINPUT_KB)).contents
                    if ri.header.dwType == RIM_TYPEKEYBOARD:
                        k = ri.keyboard
                        dt = time.monotonic() - t0
                        dname = get_dev_name(ri.header.hDevice)
                        print(
                            f"{dt:6.3f}s RAW MakeCode=0x{k.MakeCode:04X} Flags=0x{k.Flags:04X} "
                            f"VKey=0x{k.VKey:04X} Msg=0x{k.Message:04X} Dev={dname}",
                            flush=True,
                        )
        elif msg == WM_TIMER:
            if args.seconds > 0:
                user32.PostQuitMessage(0)
            return 0
        return user32.DefWindowProcW(hwnd_arg, msg, w_param, l_param)

    hinst = kernel32.GetModuleHandleW(None)
    wp = WNDPROC(wnd_proc)
    hp = HOOKPROC(ll_cb)

    wc = WNDCLASSEXW()
    wc.cbSize = ctypes.sizeof(WNDCLASSEXW)
    wc.lpfnWndProc = wp
    wc.hInstance = hinst
    wc.lpszClassName = "ColemakHangulKeyCapWnd"

    if not user32.RegisterClassExW(ctypes.byref(wc)):
        raise RuntimeError(f"RegisterClassExW failed: error {kernel32.GetLastError()}")

    hwnd = None
    hook = None
    try:
        hwnd = user32.CreateWindowExW(
            0, wc.lpszClassName, "ColemakHangulKeyCap", 0, 0, 0, 0, 0, HWND_MESSAGE, None, hinst, None
        )
        if not hwnd:
            raise RuntimeError(f"CreateWindowExW failed: error {kernel32.GetLastError()}")

        rid = RAWINPUTDEVICE(1, 6, RIDEV_INPUTSINK, hwnd)
        if not user32.RegisterRawInputDevices(ctypes.byref(rid), 1, ctypes.sizeof(RAWINPUTDEVICE)):
            raise RuntimeError(f"RegisterRawInputDevices failed: error {kernel32.GetLastError()}")

        hook = user32.SetWindowsHookExW(WH_KEYBOARD_LL, hp, None, 0)
        if not hook:
            raise RuntimeError(f"SetWindowsHookExW failed: error {kernel32.GetLastError()}")

        if args.seconds > 0:
            duration_ms = max(1, int(round(args.seconds * 1000)))
            user32.SetTimer(hwnd, 1, duration_ms, None)
            print(f"CAPTURE_STARTED ({args.seconds:g}s)", flush=True)
        else:
            # Periodic wakeup keeps Ctrl+C responsive inside GetMessageW on Windows.
            user32.SetTimer(hwnd, 1, 200, None)
            print("CAPTURE_STARTED (until Ctrl+C)", flush=True)

        msg = wintypes.MSG()
        try:
            while user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
                user32.TranslateMessage(ctypes.byref(msg))
                user32.DispatchMessageW(ctypes.byref(msg))
        except KeyboardInterrupt:
            pass
    finally:
        if hook:
            user32.UnhookWindowsHookEx(hook)
        if hwnd:
            user32.DestroyWindow(hwnd)

    print("CAPTURE_DONE", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
