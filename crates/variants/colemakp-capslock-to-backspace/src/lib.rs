use colemak_hangul_win_core::{EngineConfig, Profile};
use colemak_hangul_win_tsf::{VariantSpec, export_tsf_variant};
use windows_core::GUID;

const SPEC: VariantSpec = VariantSpec {
    clsid: GUID::from_values(
        0x9c4e_7f2a,
        0x3b18,
        0x4d6c,
        [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x24],
    ),
    clsid_str: "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6224}",
    profile_guid: GUID::from_values(
        0x9c4e_7f2a,
        0x3b18,
        0x4d6c,
        [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x34],
    ),
    display_attr_guid: GUID::from_values(
        0x9c4e_7f2a,
        0x3b18,
        0x4d6c,
        [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0x44],
    ),
    display_name: "Colemakp Hangul (Caps->Bksp)",
    config: EngineConfig {
        profile: Profile::Colemakp,
        capslock_as_backspace: true,
    },
};

export_tsf_variant!(SPEC);
