use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, KEY_WRITE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
    RegSetValueExW,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SECUREMODE,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, GUID_TFCAT_TIPCAP_UIELEMENTENABLED, ITfCategoryMgr,
    ITfInputProcessorProfileMgr,
};
use windows_core::{GUID, HSTRING, PCWSTR, Result};

use crate::variant::{LANGID_KOREAN, VariantSpec};

const CATEGORIES: [GUID; 6] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_SECUREMODE,
    GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
];

fn module_path_utf16(hmodule: HMODULE) -> Result<Vec<u16>> {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetModuleFileNameW(Some(hmodule), &mut buf) } as usize;
    if len == 0 {
        return Err(windows_core::Error::from_win32());
    }
    buf.truncate(len + 1);
    buf[len] = 0;
    Ok(buf)
}

fn reg_set_sz(subkey: &str, name: Option<&str>, value: &str) -> Result<()> {
    let subkey_w = HSTRING::from(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CLASSES_ROOT,
            PCWSTR(subkey_w.as_ptr()),
            Some(0),
            None,
            Default::default(),
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    status.ok()?;
    let value_w: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes =
        unsafe { std::slice::from_raw_parts(value_w.as_ptr() as *const u8, value_w.len() * 2) };
    let name_w = name.map(HSTRING::from);
    let name_ptr = name_w
        .as_ref()
        .map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));
    let res = unsafe { RegSetValueExW(hkey, name_ptr, Some(0), REG_SZ, Some(bytes)) };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    res.ok()
}

pub fn register_server(hmodule: HMODULE, variant: &VariantSpec) -> Result<()> {
    let dll_path_w = module_path_utf16(hmodule)?;
    let dll_path = String::from_utf16_lossy(&dll_path_w[..dll_path_w.len() - 1]);

    let clsid_key = format!("CLSID\\{}", variant.clsid_str);
    let inproc_key = format!("{clsid_key}\\InprocServer32");
    reg_set_sz(&clsid_key, None, variant.display_name)?;
    reg_set_sz(&inproc_key, None, &dll_path)?;
    reg_set_sz(&inproc_key, Some("ThreadingModel"), "Apartment")?;

    let profile_mgr: ITfInputProcessorProfileMgr =
        unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)? };

    let desc: Vec<u16> = variant.display_name.encode_utf16().collect();
    unsafe {
        profile_mgr.RegisterProfile(
            &variant.clsid,
            LANGID_KOREAN,
            &variant.profile_guid,
            &desc,
            &[],
            0,
            Default::default(),
            0,
            true,
            0,
        )?;
    }

    let cat_mgr: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
    for cat in CATEGORIES {
        unsafe {
            cat_mgr.RegisterCategory(&variant.clsid, &cat, &variant.clsid)?;
        }
    }
    Ok(())
}

pub fn unregister_server(variant: &VariantSpec) -> Result<()> {
    if let Ok(cat_mgr) = unsafe {
        CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
    } {
        for cat in CATEGORIES {
            unsafe {
                let _ = cat_mgr.UnregisterCategory(&variant.clsid, &cat, &variant.clsid);
            }
        }
    }

    if let Ok(profile_mgr) = unsafe {
        CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        )
    } {
        unsafe {
            let _ = profile_mgr.UnregisterProfile(
                &variant.clsid,
                LANGID_KOREAN,
                &variant.profile_guid,
                0,
            );
        }
    }

    let clsid_key = HSTRING::from(format!("CLSID\\{}", variant.clsid_str));
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CLASSES_ROOT, PCWSTR(clsid_key.as_ptr()));
    }
    Ok(())
}
