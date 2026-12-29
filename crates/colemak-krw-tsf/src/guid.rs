use windows_core::GUID;

/// COM CLSID for the Colemak KRW TSF text input processor.
pub const CLSID_COLEMAK_KRW: GUID = GUID::from_values(
    0x9c4e_7f2a,
    0x3b18,
    0x4d6c,
    [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x11],
);

/// Profile GUID for `colemakp` (Colemak for Korean Windows Programmers).
pub const GUID_PROFILE_COLEMAKP: GUID = GUID::from_values(
    0x9c4e_7f2a,
    0x3b18,
    0x4d6c,
    [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x12],
);

/// Profile GUID for `colemak` (Colemak for Korean Windows Users).
pub const GUID_PROFILE_COLEMAK: GUID = GUID::from_values(
    0x9c4e_7f2a,
    0x3b18,
    0x4d6c,
    [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x13],
);

/// Windows Korean (Korea) LANGID.
pub const LANGID_KOREAN: u16 = 0x0412;

pub const CLSID_COLEMAK_KRW_STR: &str = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6211}";
