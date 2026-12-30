use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use colemak_hangul_win_core::InputMode;
use windows::Win32::Foundation::{E_POINTER, POINT, RECT};
use windows::Win32::UI::TextServices::{
    GUID_LBI_INPUTMODE, ITfLangBarItem_Impl, ITfLangBarItemButton, ITfLangBarItemButton_Impl,
    ITfLangBarItemSink, ITfMenu, ITfSource, ITfSource_Impl, TF_LANGBARITEMINFO, TF_LBI_CLK_LEFT,
    TF_LBI_STATUS, TF_LBI_STYLE_BTN_BUTTON, TF_LBI_STYLE_SHOWNINTRAY, TF_LBI_TEXT, TF_LBI_TOOLTIP,
    TfLBIClick,
};
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows_core::{BOOL, BSTR, GUID, HRESULT, IUnknown, Interface, Ref, Result, implement};

use crate::text_service::ServiceState;

const CONNECT_E_CANNOTCONNECT: HRESULT = HRESULT(0x8004_0200u32 as i32);
const LANGBAR_SINK_COOKIE: u32 = 1;

#[implement(ITfLangBarItemButton, ITfSource)]
pub struct LangBarButton {
    clsid: GUID,
    display_name: &'static str,
    state: Rc<RefCell<ServiceState>>,
    sink: RefCell<Option<ITfLangBarItemSink>>,
    sink_cookie: Cell<u32>,
}

impl LangBarButton {
    pub(crate) fn new(
        clsid: GUID,
        display_name: &'static str,
        state: Rc<RefCell<ServiceState>>,
    ) -> Self {
        Self {
            clsid,
            display_name,
            state,
            sink: RefCell::new(None),
            sink_cookie: Cell::new(0),
        }
    }

    pub fn notify_update(&self) {
        if let Some(sink) = self.sink.borrow().as_ref() {
            unsafe {
                let _ = sink.OnUpdate(TF_LBI_TEXT | TF_LBI_TOOLTIP | TF_LBI_STATUS);
            }
        }
    }
}

impl ITfLangBarItem_Impl for LangBarButton_Impl {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn GetInfo(&self, pinfo: *mut TF_LANGBARITEMINFO) -> Result<()> {
        if pinfo.is_null() {
            return Err(E_POINTER.into());
        }
        let mut desc = [0u16; 32];
        for (slot, code_unit) in desc
            .iter_mut()
            .zip(self.display_name.encode_utf16().take(31))
        {
            *slot = code_unit;
        }
        unsafe {
            *pinfo = TF_LANGBARITEMINFO {
                clsidService: self.clsid,
                guidItem: GUID_LBI_INPUTMODE,
                dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
                ulSort: 0,
                szDescription: desc,
            };
        }
        Ok(())
    }

    fn GetStatus(&self) -> Result<u32> {
        Ok(0)
    }

    fn Show(&self, _fshow: BOOL) -> Result<()> {
        Ok(())
    }

    fn GetTooltipString(&self) -> Result<BSTR> {
        Ok(BSTR::from(format!(
            "{} — Hangul / English (Right Alt)",
            self.display_name
        )))
    }
}

impl ITfLangBarItemButton_Impl for LangBarButton_Impl {
    fn OnClick(&self, click: TfLBIClick, _pt: &POINT, _prcarea: *const RECT) -> Result<()> {
        if click == TF_LBI_CLK_LEFT {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let _ = self.state.borrow_mut().engine.toggle_mode();
                self.notify_update();
            }));
        }
        Ok(())
    }

    fn InitMenu(&self, _pmenu: Ref<'_, ITfMenu>) -> Result<()> {
        Ok(())
    }

    fn OnMenuSelect(&self, _wid: u32) -> Result<()> {
        Ok(())
    }

    fn GetIcon(&self) -> Result<HICON> {
        Ok(HICON::default())
    }

    fn GetText(&self) -> Result<BSTR> {
        let label = match self.state.borrow().engine.mode() {
            InputMode::Hangul => "가",
            InputMode::English => "A",
        };
        Ok(BSTR::from(label))
    }
}

impl ITfSource_Impl for LangBarButton_Impl {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<'_, IUnknown>) -> Result<u32> {
        if riid.is_null() {
            return Err(E_POINTER.into());
        }
        if unsafe { *riid } != ITfLangBarItemSink::IID {
            return Err(CONNECT_E_CANNOTCONNECT.into());
        }
        let sink: ITfLangBarItemSink = punk.ok()?.cast()?;
        *self.sink.borrow_mut() = Some(sink);
        self.sink_cookie.set(LANGBAR_SINK_COOKIE);
        Ok(LANGBAR_SINK_COOKIE)
    }

    fn UnadviseSink(&self, dwcookie: u32) -> Result<()> {
        if dwcookie == self.sink_cookie.get() {
            *self.sink.borrow_mut() = None;
            self.sink_cookie.set(0);
        }
        Ok(())
    }
}
