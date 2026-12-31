#!/usr/bin/env python3
"""Verify compiled 0412 native KbdLayerDescriptor DLLs against spec/colemakp.json."""

from __future__ import annotations

import ctypes
import ctypes.wintypes as wintypes
import json
import os
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC_PATH = ROOT / "spec" / "colemakp.json"
DIST_DIR = ROOT / "target" / "kbd"


def get_pe_info(path: Path) -> dict:
    data = path.read_bytes()
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe_off : pe_off + 4] != b"PE\x00\x00":
        raise ValueError(f"{path}: invalid PE signature")
    coff = pe_off + 4
    num_sec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt_off = coff + 20
    magic = struct.unpack_from("<H", data, opt_off)[0]
    if magic == 0x20B:
        exp_dir_off = opt_off + 112
    elif magic == 0x10B:
        exp_dir_off = opt_off + 96
    else:
        raise ValueError(f"{path}: unexpected PE magic {magic:#x}")

    checksum = struct.unpack_from("<I", data, opt_off + 64)[0]
    subsystem = struct.unpack_from("<H", data, opt_off + 68)[0]
    exp_rva, exp_size = struct.unpack_from("<II", data, exp_dir_off)

    sec_off = opt_off + opt_size
    sections = []
    section_names: list[str] = []
    for i in range(num_sec):
        s = sec_off + i * 40
        sec_name = data[s : s + 8].rstrip(b"\x00").decode("ascii", "replace")
        vsize, va, raw_size, raw_ptr = struct.unpack_from("<IIII", data, s + 8)
        sections.append((va, vsize, raw_ptr, raw_size))
        section_names.append(sec_name)

    def rva_to_off(rva: int) -> int:
        for va, vsize, raw_ptr, raw_size in sections:
            if va <= rva < va + max(vsize, raw_size):
                return raw_ptr + (rva - va)
        raise ValueError(f"RVA {rva:#x} not in sections")

    names: set[str] = set()
    if exp_rva != 0 and exp_size != 0:
        exp_off = rva_to_off(exp_rva)
        num_names = struct.unpack_from("<I", data, exp_off + 24)[0]
        names_rva = struct.unpack_from("<I", data, exp_off + 32)[0]
        names_off = rva_to_off(names_rva)
        for i in range(num_names):
            nrva = struct.unpack_from("<I", data, names_off + i * 4)[0]
            noff = rva_to_off(nrva)
            end = data.index(b"\x00", noff)
            names.add(data[noff:end].decode("ascii"))
    return {
        "exports": names,
        "subsystem": subsystem,
        "checksum": checksum,
        "sections": section_names,
    }


def verify_pe_native(path: Path) -> set[str]:
    info = get_pe_info(path)
    for required in ("KbdLayerDescriptor", "KbdNlsLayerDescriptor"):
        if required not in info["exports"]:
            raise AssertionError(f"{path} missing {required} export ({info['exports']})")
    if info["subsystem"] != 1:
        raise AssertionError(f"{path} PE Subsystem must be 1 (NATIVE), got {info['subsystem']}")
    if info["checksum"] == 0:
        raise AssertionError(f"{path} PE CheckSum must be non-zero (/RELEASE)")
    if ".data" not in info["sections"]:
        raise AssertionError(f"{path} missing .data section ({info['sections']})")
    return info["exports"]


if os.name == "nt":
    class VSC_VK(ctypes.Structure):
        _fields_ = [("Vsc", ctypes.c_ubyte), ("Vk", ctypes.c_ushort)]

    class VK_TO_WCHAR_TABLE(ctypes.Structure):
        _fields_ = [
            ("pVkToWchars", ctypes.c_void_p),
            ("nModifications", ctypes.c_ubyte),
            ("cbSize", ctypes.c_ubyte),
        ]

    class KBDTABLES(ctypes.Structure):
        _fields_ = [
            ("pCharModifiers", ctypes.c_void_p),
            ("pVkToWcharTable", ctypes.POINTER(VK_TO_WCHAR_TABLE)),
            ("pDeadKey", ctypes.c_void_p),
            ("pKeyNames", ctypes.c_void_p),
            ("pKeyNamesExt", ctypes.c_void_p),
            ("pKeyNamesDead", ctypes.c_void_p),
            ("pusVSCtoVK", ctypes.POINTER(ctypes.c_ushort)),
            ("bMaxVSCtoVK", ctypes.c_ubyte),
            ("pVSCtoVK_E0", ctypes.POINTER(VSC_VK)),
            ("pVSCtoVK_E1", ctypes.c_void_p),
            ("fLocaleFlags", ctypes.c_uint32),
            ("nLgMax", ctypes.c_ubyte),
            ("cbLgEntry", ctypes.c_ubyte),
            ("pLigature", ctypes.c_void_p),
            ("dwType", ctypes.c_uint32),
            ("dwSubType", ctypes.c_uint32),
        ]

    class VK_FPARAM(ctypes.Structure):
        _fields_ = [
            ("NLSFEProcIndex", ctypes.c_ubyte),
            ("NLSFEProcParam", ctypes.c_uint32),
        ]

    class VK_F(ctypes.Structure):
        _fields_ = [
            ("Vk", ctypes.c_ubyte),
            ("NLSFEProcType", ctypes.c_ubyte),
            ("NLSFEProcCurrent", ctypes.c_ubyte),
            ("NLSFEProcSwitch", ctypes.c_ubyte),
            ("NLSFEProc", VK_FPARAM * 8),
            ("NLSFEProcAlt", VK_FPARAM * 8),
        ]

    class KBDNLSTABLES(ctypes.Structure):
        _fields_ = [
            ("OEMIdentifier", ctypes.c_uint16),
            ("LayoutInformation", ctypes.c_uint16),
            ("NumOfVkToF", ctypes.c_uint32),
            ("pVkToF", ctypes.POINTER(VK_F)),
            ("NumOfMouseVKey", ctypes.c_int32),
            ("pusMouseVKey", ctypes.POINTER(ctypes.c_ushort)),
        ]

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
    kernel32.LoadLibraryExW.restype = wintypes.HMODULE
    kernel32.GetProcAddress.argtypes = [wintypes.HMODULE, ctypes.c_char_p]
    kernel32.GetProcAddress.restype = ctypes.c_void_p
    kernel32.FreeLibrary.argtypes = [wintypes.HMODULE]
    kernel32.FreeLibrary.restype = wintypes.BOOL


def verify_x64_runtime(
    dll_path: Path,
    spec: dict,
    profile: str,
    capslock_to_backspace: bool,
    expected_subtype: int,
    expected_e0_1d: int,
    expected_e0_38: int,
) -> None:
    if os.name != "nt":
        raise RuntimeError("Runtime DLL verification requires Windows")

    hmod = kernel32.LoadLibraryExW(str(dll_path.resolve()), None, 0x00000001)
    if not hmod:
        raise ctypes.WinError(ctypes.get_last_error())

    try:
        addr = kernel32.GetProcAddress(hmod, b"KbdLayerDescriptor")
        if not addr:
            raise AssertionError(f"{dll_path.name}: KbdLayerDescriptor export not found")
        fn = ctypes.CFUNCTYPE(ctypes.POINTER(KBDTABLES))(addr)
        kbd = fn().contents

        if kbd.fLocaleFlags & 0x00000001:
            raise AssertionError(f"{dll_path.name}: KLLF_ALTGR must not be set ({kbd.fLocaleFlags:#x})")
        if (kbd.fLocaleFlags >> 16) != 1:
            raise AssertionError(f"{dll_path.name}: KBD_VERSION must be 1 ({kbd.fLocaleFlags:#x})")
        if kbd.bMaxVSCtoVK != 128:
            raise AssertionError(f"{dll_path.name}: bMaxVSCtoVK={kbd.bMaxVSCtoVK}, expected 128")
        if kbd.dwType != 8 or kbd.dwSubType != expected_subtype:
            raise AssertionError(
                f"{dll_path.name}: dwType/dwSubType=({kbd.dwType}, {kbd.dwSubType}), expected (8, {expected_subtype})"
            )

        caps_vk = kbd.pusVSCtoVK[0x3A] & 0xFF
        expected_caps_vk = 0x08 if capslock_to_backspace else 0x14
        if caps_vk != expected_caps_vk:
            raise AssertionError(f"{dll_path.name}: CapsLock VK={caps_vk:#x}, expected {expected_caps_vk:#x}")

        # Verify E0 mappings match the target Korean base layout (kbd103 / kbd101a / kbd101b).
        e0_map: dict[int, int] = {}
        i = 0
        while kbd.pVSCtoVK_E0[i].Vsc != 0:
            e0_map[kbd.pVSCtoVK_E0[i].Vsc] = kbd.pVSCtoVK_E0[i].Vk
            i += 1
        for vsc, expected_vk in (
            (0x1D, expected_e0_1d),
            (0x38, expected_e0_38),
            (0xF1, 0x0519),
            (0xF2, 0x0515),
        ):
            actual_vk = e0_map.get(vsc)
            if actual_vk != expected_vk:
                raise AssertionError(
                    f"{dll_path.name}: E0 0x{vsc:02X} mapped to {actual_vk!r}, expected 0x{expected_vk:04X}"
                )

        nls_addr = kernel32.GetProcAddress(hmod, b"KbdNlsLayerDescriptor")
        if not nls_addr:
            raise AssertionError(f"{dll_path.name}: KbdNlsLayerDescriptor export not found")
        nls_fn = ctypes.CFUNCTYPE(ctypes.POINTER(KBDNLSTABLES))(nls_addr)
        nls = nls_fn().contents
        if (nls.OEMIdentifier, nls.LayoutInformation, nls.NumOfVkToF, nls.NumOfMouseVKey) != (0, 0, 1, 0):
            raise AssertionError(
                f"{dll_path.name}: unexpected KBDNLSTABLES header "
                f"({nls.OEMIdentifier}, {nls.LayoutInformation}, {nls.NumOfVkToF}, {nls.NumOfMouseVKey})"
            )
        vf = nls.pVkToF[0]
        if vf.Vk != 0xBB or (vf.NLSFEProc[4].NLSFEProcIndex, vf.NLSFEProc[4].NLSFEProcParam) != (3, 23):
            raise AssertionError(
                f"{dll_path.name}: unexpected pVkToF[0] Vk=0x{vf.Vk:02X} "
                f"Proc[4]=({vf.NLSFEProc[4].NLSFEProcIndex}, {vf.NLSFEProc[4].NLSFEProcParam})"
            )

        # Verify Colemak S (physical KeyD, sc=0x20) -> VK_S (0x53), Colemak R (KeyS, sc=0x1F) -> VK_R (0x52).
        if (kbd.pusVSCtoVK[0x20] & 0xFF) != 0x53 or (kbd.pusVSCtoVK[0x1F] & 0xFF) != 0x52:
            raise AssertionError(f"{dll_path.name}: Colemak VK check failed for sc 0x20 / 0x1F")

        vk_map: dict[int, tuple[int, str, str]] = {}
        idx = 0
        while True:
            tbl = kbd.pVkToWcharTable[idx]
            if not tbl.pVkToWchars:
                break
            if tbl.nModifications >= 2:
                ptr = tbl.pVkToWchars
                while True:
                    vk = ctypes.c_ubyte.from_address(ptr).value
                    attr = ctypes.c_ubyte.from_address(ptr + 1).value
                    if vk == 0:
                        break
                    w0 = ctypes.c_ushort.from_address(ptr + 2).value
                    w1 = ctypes.c_ushort.from_address(ptr + 4).value
                    vk_map[vk] = (attr, chr(w0), chr(w1))
                    ptr += tbl.cbSize
            idx += 1

        for key in spec["keys"]:
            sc = int(key["scancode"], 16)
            vk = kbd.pusVSCtoVK[sc] & 0xFF
            if vk not in vk_map:
                raise AssertionError(f"{dll_path.name}: {key['code']} (vk={vk:#x}) missing")
            attr, actual_base, actual_shift = vk_map[vk]
            exp_base = key[profile]["base"]
            exp_shift = key[profile]["shift"]
            if (actual_base, actual_shift) != (exp_base, exp_shift):
                raise AssertionError(
                    f"{dll_path.name}: {key['code']} got {(actual_base, actual_shift)}, expected {(exp_base, exp_shift)}"
                )
            is_alpha = exp_base.isalpha() and exp_shift == exp_base.upper()
            expected_caplok = 0x01 if is_alpha else 0x00
            if (attr & 0x01) != expected_caplok:
                raise AssertionError(f"{dll_path.name}: {key['code']} CAPLOK mismatch")

        print(
            f"OK: {dll_path.name} verified (47/47 {profile} keys, AltGr=off, KBD_VERSION=1, "
            f"dwType=8/{expected_subtype}, CapsLock_VK={caps_vk:#x}, "
            f"E0_1D=0x{expected_e0_1d:04X}, E0_38=0x{expected_e0_38:04X}, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)"
        )
    finally:
        kernel32.FreeLibrary(hmod)


def main() -> int:
    spec = json.loads(SPEC_PATH.read_text(encoding="utf-8"))
    base_variants = [
        ("colemak_kr_kbd", "colemak", False),
        ("colemakp_kr_kbd", "colemakp", False),
        ("colemak_caps_kr_kbd", "colemak", True),
        ("colemakp_caps_kr_kbd", "colemakp", True),
    ]
    layout_types = [
        ("", 6, 0x01A3, 0x01A5),      # kbd103.dll
        ("_101a", 0, 0x0519, 0x0515), # kbd101a.dll
        ("_101b", 4, 0x0515, 0x0519), # kbd101b.dll
    ]
    for stem, profile, caps_bksp in base_variants:
        for suffix, expected_subtype, expected_e0_1d, expected_e0_38 in layout_types:
            dll_name = f"{stem}{suffix}.dll"
            x64_path = DIST_DIR / "x64" / dll_name
            if not x64_path.exists():
                print(f"FAIL: missing {x64_path}", file=sys.stderr)
                return 1
            verify_pe_native(x64_path)
            verify_x64_runtime(
                x64_path,
                spec,
                profile,
                caps_bksp,
                expected_subtype,
                expected_e0_1d,
                expected_e0_38,
            )

            wow64_path = DIST_DIR / "wow64" / dll_name
            if wow64_path.exists():
                verify_pe_native(wow64_path)
                print(f"OK: wow64/{dll_name} PE native (subsystem=1, checksum!=0, .data)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
