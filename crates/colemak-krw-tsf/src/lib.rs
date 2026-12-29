pub mod class_factory;
pub mod edit_session;
pub mod guid;
pub mod register;
pub mod text_service;

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, E_FAIL, HMODULE, S_FALSE, S_OK,
};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_core::{GUID, HRESULT, Interface};

use crate::class_factory::ClassFactory;
use crate::guid::CLSID_COLEMAK_KRW;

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

/// # Safety
/// Called by the Windows loader according to the `DllMain` contract.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    hinst: HMODULE,
    reason: u32,
    _reserved: *mut c_void,
) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        MODULE_HANDLE.store(hinst.0 as isize, Ordering::Release);
    }
    1
}

/// # Safety
/// `rclsid`, `riid`, and `ppv` must follow the COM `DllGetClassObject` contract.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_FAIL;
    }
    let clsid = unsafe { *rclsid };
    if clsid != CLSID_COLEMAK_KRW {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = ClassFactory.into();
    unsafe { factory.query(riid, ppv) }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if OBJECT_COUNT.load(Ordering::Acquire) == 0 && LOCK_COUNT.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

/// # Safety
/// Must be called from a COM-initialized process with registry write privileges.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let raw = MODULE_HANDLE.load(Ordering::Acquire);
    if raw == 0 {
        return E_FAIL;
    }
    let hmodule = HMODULE(raw as *mut c_void);
    match register::register_server(hmodule) {
        Ok(()) => S_OK,
        Err(e) => e.code(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    match register::unregister_server() {
        Ok(()) => S_OK,
        Err(e) => e.code(),
    }
}
