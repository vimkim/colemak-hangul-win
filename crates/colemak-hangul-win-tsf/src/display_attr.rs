use std::cell::Cell;
use std::mem::ManuallyDrop;

use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER, S_FALSE};
use windows::Win32::System::Variant::{VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_I4};
use windows::Win32::UI::TextServices::{
    GUID_PROP_ATTRIBUTE, IEnumTfDisplayAttributeInfo, IEnumTfDisplayAttributeInfo_Impl, ITfContext,
    ITfDisplayAttributeInfo, ITfDisplayAttributeInfo_Impl, ITfRange, TF_ATTR_INPUT, TF_CT_NONE,
    TF_DA_COLOR, TF_DA_COLOR_0, TF_DISPLAYATTRIBUTE, TF_LS_DOT,
};
use windows_core::{BOOL, BSTR, GUID, Result, implement};

use crate::{dec_object_count, inc_object_count};

pub const COMPOSITION_ATTR_DESCRIPTION: &str = "Hangul Composition";

pub const DEFAULT_DISPLAY_ATTRIBUTE: TF_DISPLAYATTRIBUTE = TF_DISPLAYATTRIBUTE {
    crText: TF_DA_COLOR {
        r#type: TF_CT_NONE,
        Anonymous: TF_DA_COLOR_0 { nIndex: 0 },
    },
    crBk: TF_DA_COLOR {
        r#type: TF_CT_NONE,
        Anonymous: TF_DA_COLOR_0 { nIndex: 0 },
    },
    lsStyle: TF_LS_DOT,
    fBoldLine: BOOL(0),
    crLine: TF_DA_COLOR {
        r#type: TF_CT_NONE,
        Anonymous: TF_DA_COLOR_0 { nIndex: 0 },
    },
    bAttr: TF_ATTR_INPUT,
};

#[implement(ITfDisplayAttributeInfo)]
pub struct DisplayAttributeInfo {
    guid: GUID,
    attr: Cell<TF_DISPLAYATTRIBUTE>,
}

impl DisplayAttributeInfo {
    pub fn new(guid: GUID) -> Self {
        inc_object_count();
        Self {
            guid,
            attr: Cell::new(DEFAULT_DISPLAY_ATTRIBUTE),
        }
    }
}

impl Drop for DisplayAttributeInfo {
    fn drop(&mut self) {
        dec_object_count();
    }
}

impl ITfDisplayAttributeInfo_Impl for DisplayAttributeInfo_Impl {
    fn GetGUID(&self) -> Result<GUID> {
        Ok(self.guid)
    }

    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from(COMPOSITION_ATTR_DESCRIPTION))
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn GetAttributeInfo(&self, pda: *mut TF_DISPLAYATTRIBUTE) -> Result<()> {
        if pda.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *pda = self.attr.get();
        }
        Ok(())
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn SetAttributeInfo(&self, pda: *const TF_DISPLAYATTRIBUTE) -> Result<()> {
        if pda.is_null() {
            return Err(E_POINTER.into());
        }
        self.attr.set(unsafe { *pda });
        Ok(())
    }

    fn Reset(&self) -> Result<()> {
        self.attr.set(DEFAULT_DISPLAY_ATTRIBUTE);
        Ok(())
    }
}

#[implement(IEnumTfDisplayAttributeInfo)]
pub struct EnumDisplayAttributeInfo {
    guid: GUID,
    index: Cell<usize>,
}

impl EnumDisplayAttributeInfo {
    pub fn new(guid: GUID) -> Self {
        Self::with_index(guid, 0)
    }

    fn with_index(guid: GUID, index: usize) -> Self {
        inc_object_count();
        Self {
            guid,
            index: Cell::new(index.min(1)),
        }
    }
}

impl Drop for EnumDisplayAttributeInfo {
    fn drop(&mut self) {
        dec_object_count();
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for EnumDisplayAttributeInfo_Impl {
    fn Clone(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(EnumDisplayAttributeInfo::with_index(self.guid, self.index.get()).into())
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn Next(
        &self,
        ulcount: u32,
        rginfo: *mut Option<ITfDisplayAttributeInfo>,
        pcfetched: *mut u32,
    ) -> Result<()> {
        if ulcount > 1 && pcfetched.is_null() {
            return Err(E_INVALIDARG.into());
        }
        if ulcount > 0 && rginfo.is_null() {
            return Err(E_POINTER.into());
        }
        let fetched = if ulcount > 0 && self.index.get() == 0 {
            let info: ITfDisplayAttributeInfo = DisplayAttributeInfo::new(self.guid).into();
            unsafe {
                std::ptr::write(rginfo, Some(info));
            }
            self.index.set(1);
            1
        } else {
            0
        };
        if !pcfetched.is_null() {
            unsafe {
                *pcfetched = fetched;
            }
        }
        if fetched == ulcount {
            Ok(())
        } else {
            Err(S_FALSE.into())
        }
    }

    fn Reset(&self) -> Result<()> {
        self.index.set(0);
        Ok(())
    }

    fn Skip(&self, ulcount: u32) -> Result<()> {
        let cur = self.index.get();
        let remaining = 1usize.saturating_sub(cur);
        if (ulcount as usize) <= remaining {
            self.index.set(cur + ulcount as usize);
            Ok(())
        } else {
            self.index.set(1);
            Err(S_FALSE.into())
        }
    }
}

pub(crate) fn variant_i4(value: i32) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_I4,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 { lVal: value },
            }),
        },
    }
}

/// Applies the registered `GUID_PROP_ATTRIBUTE` atom to the active composition range (best-effort).
pub(crate) unsafe fn apply_display_attribute(
    context: &ITfContext,
    ec: u32,
    range: &ITfRange,
    atom: Option<u32>,
) {
    if let Some(atom) = atom
        && atom != 0
        && let Ok(prop) = unsafe { context.GetProperty(&GUID_PROP_ATTRIBUTE) }
    {
        let val = variant_i4(atom as i32);
        unsafe {
            let _ = prop.SetValue(ec, range, &val);
        }
    }
}

/// Clears `GUID_PROP_ATTRIBUTE` from a composition range (best-effort).
pub(crate) unsafe fn clear_display_attribute(context: &ITfContext, ec: u32, range: &ITfRange) {
    if let Ok(prop) = unsafe { context.GetProperty(&GUID_PROP_ATTRIBUTE) } {
        unsafe {
            let _ = prop.Clear(ec, range);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use colemak_hangul_win_core::{EngineConfig, Profile};
    use windows::Win32::UI::TextServices::{
        ITfDisplayAttributeProvider, ITfTextInputProcessorEx, TF_LS_SOLID,
    };
    use windows_core::Interface;

    use crate::text_service::ColemakHangulWinTextService;
    use crate::variant::VariantSpec;

    const TEST_ATTR_GUID: GUID = GUID::from_values(
        0x9c4e_7f2a,
        0x3b18,
        0x4d6c,
        [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0xfe],
    );

    const OTHER_GUID: GUID = GUID::from_values(
        0x9c4e_7f2a,
        0x3b18,
        0x4d6c,
        [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0xff],
    );

    const TEST_VARIANT: VariantSpec = VariantSpec {
        clsid: GUID::from_values(
            0x9c4e_7f2a,
            0x3b18,
            0x4d6c,
            [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0xf0],
        ),
        clsid_str: "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D62F0}",
        profile_guid: GUID::from_values(
            0x9c4e_7f2a,
            0x3b18,
            0x4d6c,
            [0xa2, 0x51, 0x7e, 0x0b, 0x4f, 0x8d, 0x62, 0xf1],
        ),
        display_attr_guid: TEST_ATTR_GUID,
        display_name: "Test Variant",
        config: EngineConfig {
            profile: Profile::Colemakp,
            capslock_as_backspace: false,
        },
    };

    #[test]
    fn display_attribute_info_roundtrip_and_reset() {
        let info: ITfDisplayAttributeInfo = DisplayAttributeInfo::new(TEST_ATTR_GUID).into();
        unsafe {
            assert_eq!(info.GetGUID().unwrap(), TEST_ATTR_GUID);
            assert_eq!(
                info.GetDescription().unwrap().to_string(),
                COMPOSITION_ATTR_DESCRIPTION
            );

            assert_eq!(
                info.GetAttributeInfo(std::ptr::null_mut())
                    .unwrap_err()
                    .code(),
                E_POINTER
            );
            assert_eq!(
                info.SetAttributeInfo(std::ptr::null()).unwrap_err().code(),
                E_POINTER
            );

            let mut attr = TF_DISPLAYATTRIBUTE::default();
            info.GetAttributeInfo(&mut attr).unwrap();
            assert_eq!(attr.crText.r#type, TF_CT_NONE);
            assert_eq!(attr.crBk.r#type, TF_CT_NONE);
            assert_eq!(attr.crLine.r#type, TF_CT_NONE);
            assert_eq!(attr.lsStyle, TF_LS_DOT);
            assert!(!attr.fBoldLine.as_bool());
            assert_eq!(attr.bAttr, TF_ATTR_INPUT);

            let custom = TF_DISPLAYATTRIBUTE {
                lsStyle: TF_LS_SOLID,
                fBoldLine: BOOL(1),
                ..DEFAULT_DISPLAY_ATTRIBUTE
            };
            info.SetAttributeInfo(&custom).unwrap();
            let mut updated = TF_DISPLAYATTRIBUTE::default();
            info.GetAttributeInfo(&mut updated).unwrap();
            assert_eq!(updated.lsStyle, TF_LS_SOLID);
            assert!(updated.fBoldLine.as_bool());

            info.Reset().unwrap();
            let mut reset = TF_DISPLAYATTRIBUTE::default();
            info.GetAttributeInfo(&mut reset).unwrap();
            assert_eq!(reset.lsStyle, TF_LS_DOT);
            assert!(!reset.fBoldLine.as_bool());
        }
    }

    #[test]
    fn enum_display_attribute_info_semantics() {
        let enumerator: IEnumTfDisplayAttributeInfo =
            EnumDisplayAttributeInfo::new(TEST_ATTR_GUID).into();
        let vtbl = Interface::vtable(&enumerator);
        let raw = Interface::as_raw(&enumerator);
        unsafe {
            let mut invalid_slots: [Option<ITfDisplayAttributeInfo>; 2] = [None, None];
            let hr = (vtbl.Next)(
                raw,
                invalid_slots.len() as u32,
                invalid_slots.as_mut_ptr().cast(),
                std::ptr::null_mut(),
            );
            assert_eq!(hr, E_INVALIDARG);

            let mut one_slot: [Option<ITfDisplayAttributeInfo>; 1] = [None];
            let mut fetched = 99;
            let hr = (vtbl.Next)(
                raw,
                one_slot.len() as u32,
                one_slot.as_mut_ptr().cast(),
                &mut fetched,
            );
            assert_eq!(hr.0, 0);
            assert_eq!(fetched, 1);
            assert_eq!(
                one_slot[0].as_ref().unwrap().GetGUID().unwrap(),
                TEST_ATTR_GUID
            );

            let mut empty_slot: [Option<ITfDisplayAttributeInfo>; 1] = [None];
            fetched = 99;
            let hr = (vtbl.Next)(
                raw,
                empty_slot.len() as u32,
                empty_slot.as_mut_ptr().cast(),
                &mut fetched,
            );
            assert_eq!(hr, S_FALSE);
            assert_eq!(fetched, 0);
            assert!(empty_slot[0].is_none());

            enumerator.Reset().unwrap();
            let mut two_slots: [Option<ITfDisplayAttributeInfo>; 2] = [None, None];
            fetched = 99;
            let hr = (vtbl.Next)(
                raw,
                two_slots.len() as u32,
                two_slots.as_mut_ptr().cast(),
                &mut fetched,
            );
            assert_eq!(hr, S_FALSE);
            assert_eq!(fetched, 1);
            assert_eq!(
                two_slots[0].as_ref().unwrap().GetGUID().unwrap(),
                TEST_ATTR_GUID
            );
            assert!(two_slots[1].is_none());

            enumerator.Reset().unwrap();
            let cloned = enumerator.Clone().unwrap();
            assert_eq!((vtbl.Skip)(raw, 1).0, 0);
            assert_eq!((vtbl.Skip)(raw, 1), S_FALSE);

            let mut cloned_slot: [Option<ITfDisplayAttributeInfo>; 1] = [None];
            fetched = 0;
            let cloned_hr = (Interface::vtable(&cloned).Next)(
                Interface::as_raw(&cloned),
                cloned_slot.len() as u32,
                cloned_slot.as_mut_ptr().cast(),
                &mut fetched,
            );
            assert_eq!(cloned_hr.0, 0);
            assert_eq!(fetched, 1);
            assert_eq!(
                cloned_slot[0].as_ref().unwrap().GetGUID().unwrap(),
                TEST_ATTR_GUID
            );
        }
    }

    #[test]
    fn text_service_implements_display_attribute_provider_without_activate() {
        let service: ITfTextInputProcessorEx =
            ColemakHangulWinTextService::new(&TEST_VARIANT).into();
        let provider: ITfDisplayAttributeProvider = service.cast().unwrap();
        unsafe {
            assert_eq!(
                provider
                    .GetDisplayAttributeInfo(std::ptr::null())
                    .unwrap_err()
                    .code(),
                E_POINTER
            );
            assert_eq!(
                provider
                    .GetDisplayAttributeInfo(&OTHER_GUID)
                    .unwrap_err()
                    .code(),
                E_INVALIDARG
            );
            let info = provider.GetDisplayAttributeInfo(&TEST_ATTR_GUID).unwrap();
            assert_eq!(info.GetGUID().unwrap(), TEST_ATTR_GUID);

            let enumerator = provider.EnumDisplayAttributeInfo().unwrap();
            let mut slot: [Option<ITfDisplayAttributeInfo>; 1] = [None];
            let mut fetched = 0;
            enumerator.Next(&mut slot, &mut fetched).unwrap();
            assert_eq!(fetched, 1);
            assert_eq!(slot[0].as_ref().unwrap().GetGUID().unwrap(), TEST_ATTR_GUID);
        }
    }

    #[test]
    fn variant_i4_sets_vt_and_lval() {
        let val = variant_i4(42);
        unsafe {
            assert_eq!(val.Anonymous.Anonymous.vt, VT_I4);
            assert_eq!(val.Anonymous.Anonymous.Anonymous.lVal, 42);
        }
    }
}
