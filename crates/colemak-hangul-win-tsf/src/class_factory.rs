use std::ffi::c_void;

use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::Win32::UI::TextServices::ITfTextInputProcessorEx;
use windows_core::{BOOL, GUID, IUnknown, Interface, Ref, Result, implement};

use crate::text_service::ColemakHangulWinTextService;
use crate::variant::VariantSpec;
use crate::{dec_lock_count, inc_lock_count};

#[implement(IClassFactory)]
pub struct ClassFactory {
    variant: &'static VariantSpec,
}

impl ClassFactory {
    pub fn new(variant: &'static VariantSpec) -> Self {
        Self { variant }
    }
}

impl IClassFactory_Impl for ClassFactory_Impl {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> Result<()> {
        if riid.is_null() || ppvobject.is_null() {
            return Err(E_POINTER.into());
        }
        if punkouter.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let service: ITfTextInputProcessorEx = ColemakHangulWinTextService::new(self.variant).into();
        unsafe { service.query(riid, ppvobject).ok() }
    }

    fn LockServer(&self, flock: BOOL) -> Result<()> {
        if flock.as_bool() {
            inc_lock_count();
        } else {
            dec_lock_count();
        }
        Ok(())
    }
}
