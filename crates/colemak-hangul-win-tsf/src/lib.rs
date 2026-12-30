pub mod class_factory;
pub mod display_attr;
pub mod edit_session;
pub mod langbar;
pub mod register;
pub mod shortcut_hook;
pub mod text_service;
pub mod variant;

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, E_FAIL, HMODULE, S_FALSE, S_OK};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_core::{GUID, HRESULT, Interface};

use crate::class_factory::ClassFactory;
pub use crate::variant::{LANGID_KOREAN, VariantSpec};
pub use windows::Win32::Foundation::HMODULE as WinHModule;
pub use windows_core::{GUID as WinGuid, HRESULT as WinHResult};

static MODULE_HANDLE: AtomicIsize = AtomicIsize::new(0);
static OBJECT_COUNT: AtomicU32 = AtomicU32::new(0);
static LOCK_COUNT: AtomicU32 = AtomicU32::new(0);

pub(crate) fn inc_object_count() {
    OBJECT_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn dec_object_count() {
    OBJECT_COUNT.fetch_sub(1, Ordering::Relaxed);
}

pub(crate) fn inc_lock_count() {
    LOCK_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn dec_lock_count() {
    LOCK_COUNT.fetch_sub(1, Ordering::Relaxed);
}

pub fn dll_main(hinst: HMODULE, reason: u32) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        MODULE_HANDLE.store(hinst.0 as isize, Ordering::Release);
    }
    1
}

/// # Safety
/// `rclsid`, `riid`, and `ppv` must follow the COM `DllGetClassObject` contract.
pub unsafe fn dll_get_class_object(
    variant: &'static VariantSpec,
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_FAIL;
    }
    let clsid = unsafe { *rclsid };
    if clsid != variant.clsid {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = ClassFactory::new(variant).into();
    unsafe { factory.query(riid, ppv) }
}

pub fn dll_can_unload_now() -> HRESULT {
    if OBJECT_COUNT.load(Ordering::Acquire) == 0 && LOCK_COUNT.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

/// # Safety
/// Must be called from a COM-initialized process with registry write privileges.
pub unsafe fn dll_register_server(variant: &VariantSpec) -> HRESULT {
    let raw = MODULE_HANDLE.load(Ordering::Acquire);
    if raw == 0 {
        return E_FAIL;
    }
    let hmodule = HMODULE(raw as *mut c_void);
    match register::register_server(hmodule, variant) {
        Ok(()) => S_OK,
        Err(e) => e.code(),
    }
}

pub fn dll_unregister_server(variant: &VariantSpec) -> HRESULT {
    match register::unregister_server(variant) {
        Ok(()) => S_OK,
        Err(e) => e.code(),
    }
}

/// Exports the 5 COM/TSF entry points for a single immutable [`VariantSpec`].
#[macro_export]
macro_rules! export_tsf_variant {
    ($spec:expr) => {
        /// # Safety
        /// Called by the Windows loader according to the `DllMain` contract.
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn DllMain(
            hinst: $crate::WinHModule,
            reason: u32,
            _reserved: *mut ::core::ffi::c_void,
        ) -> i32 {
            $crate::dll_main(hinst, reason)
        }

        /// # Safety
        /// `rclsid`, `riid`, and `ppv` must follow the COM `DllGetClassObject` contract.
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn DllGetClassObject(
            rclsid: *const $crate::WinGuid,
            riid: *const $crate::WinGuid,
            ppv: *mut *mut ::core::ffi::c_void,
        ) -> $crate::WinHResult {
            unsafe { $crate::dll_get_class_object(&$spec, rclsid, riid, ppv) }
        }

        #[unsafe(no_mangle)]
        pub extern "system" fn DllCanUnloadNow() -> $crate::WinHResult {
            $crate::dll_can_unload_now()
        }

        /// # Safety
        /// Must be called from a COM-initialized process with registry write privileges.
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn DllRegisterServer() -> $crate::WinHResult {
            unsafe { $crate::dll_register_server(&$spec) }
        }

        #[unsafe(no_mangle)]
        pub extern "system" fn DllUnregisterServer() -> $crate::WinHResult {
            $crate::dll_unregister_server(&$spec)
        }
    };
}
