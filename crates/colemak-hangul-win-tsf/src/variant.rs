use colemak_hangul_win_core::EngineConfig;
use windows_core::GUID;

/// Windows Korean (Korea) LANGID.
pub const LANGID_KOREAN: u16 = 0x0412;

/// Static configuration defining one immutable TSF IME DLL variant.
#[derive(Debug, Clone, Copy)]
pub struct VariantSpec {
    pub clsid: GUID,
    pub clsid_str: &'static str,
    pub profile_guid: GUID,
    pub display_attr_guid: GUID,
    pub display_name: &'static str,
    pub config: EngineConfig,
}
