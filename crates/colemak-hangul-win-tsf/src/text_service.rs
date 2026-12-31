use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use colemak_hangul_win_core::{InputEngine, Modifiers};
use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER, FALSE, LPARAM, TRUE, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_BACK,
    VK_CAPITAL, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, IEnumTfDisplayAttributeInfo, ITfCategoryMgr, ITfComposition,
    ITfCompositionSink, ITfCompositionSink_Impl, ITfContext, ITfDisplayAttributeInfo,
    ITfDisplayAttributeProvider, ITfDisplayAttributeProvider_Impl, ITfEditSession,
    ITfKeyEventSink, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfLangBarItem, ITfLangBarItemButton,
    ITfLangBarItemMgr, ITfTextInputProcessor_Impl, ITfTextInputProcessorEx,
    ITfTextInputProcessorEx_Impl, ITfThreadMgr, TF_E_SYNCHRONOUS, TF_ES_ASYNC, TF_ES_READWRITE,
    TF_ES_SYNC,
};
use windows_core::{BOOL, ComObject, GUID, IUnknownImpl, Interface, Ref, Result, implement};

use crate::display_attr::{
    DisplayAttributeInfo, EnumDisplayAttributeInfo, clear_display_attribute,
};
use crate::edit_session::CommitAndComposeEditSession;
use crate::langbar::LangBarButton;
use crate::shortcut_hook;
use crate::variant::VariantSpec;
use crate::{dec_object_count, inc_object_count};

#[derive(Default)]
pub struct CompositionSlot(pub Option<ITfComposition>);

pub(crate) struct ServiceState {
    thread_mgr: Option<ITfThreadMgr>,
    client_id: u32,
    display_attr_atom: Option<u32>,
    pub(crate) engine: InputEngine,
}

impl ServiceState {
    fn new(variant: &VariantSpec) -> Self {
        Self {
            thread_mgr: None,
            client_id: 0,
            display_attr_atom: None,
            engine: InputEngine::new(variant.config),
        }
    }
}

#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfCompositionSink,
    ITfDisplayAttributeProvider
)]
pub struct ColemakHangulWinTextService {
    variant: &'static VariantSpec,
    state: Rc<RefCell<ServiceState>>,
    composition: Rc<RefCell<CompositionSlot>>,
    langbar: RefCell<Option<ComObject<LangBarButton>>>,
    hook_installed: Cell<bool>,
}

impl ColemakHangulWinTextService {
    pub fn new(variant: &'static VariantSpec) -> Self {
        inc_object_count();
        Self {
            variant,
            state: Rc::new(RefCell::new(ServiceState::new(variant))),
            composition: Rc::new(RefCell::new(CompositionSlot::default())),
            langbar: RefCell::new(None),
            hook_installed: Cell::new(false),
        }
    }
}

impl Drop for ColemakHangulWinTextService {
    fn drop(&mut self) {
        if self.hook_installed.replace(false) {
            shortcut_hook::uninstall();
        }
        dec_object_count();
    }
}

fn extract_scancode(lparam: LPARAM) -> u16 {
    let raw = ((lparam.0 >> 16) & 0xff) as u16;
    let extended = ((lparam.0 >> 24) & 1) != 0;
    if extended { 0xe000 | raw } else { raw }
}

fn read_modifiers() -> Modifiers {
    unsafe {
        let down = |vk: u16| (GetKeyState(i32::from(vk)) as u16 & 0x8000) != 0;
        let toggled = |vk: u16| (GetKeyState(i32::from(vk)) as u16 & 0x0001) != 0;
        Modifiers {
            shift: down(VK_SHIFT.0),
            ctrl: down(VK_CONTROL.0),
            alt: down(VK_MENU.0),
            win: down(VK_LWIN.0) || down(VK_RWIN.0),
            caps_lock: toggled(VK_CAPITAL.0),
        }
    }
}

fn send_backspace() {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_BACK,
                    wScan: 0x0e,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_BACK,
                    wScan: 0x0e,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

impl ColemakHangulWinTextService_Impl {
    fn activate_inner(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        let mgr = ptim.ok()?.clone();
        let keystroke_mgr: ITfKeystrokeMgr = mgr.cast()?;
        let sink: ITfKeyEventSink = self.to_interface();
        unsafe { keystroke_mgr.AdviseKeyEventSink(tid, &sink, true)? };

        let display_attr_atom = unsafe {
            CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
                .and_then(|cat_mgr| cat_mgr.RegisterGUID(&self.variant.display_attr_guid))
                .ok()
                .filter(|&atom| atom != 0)
        };

        {
            let mut st = self.state.borrow_mut();
            st.thread_mgr = Some(mgr.clone());
            st.client_id = tid;
            st.display_attr_atom = display_attr_atom;
            st.engine.reset();
        }

        if !self.hook_installed.get() && shortcut_hook::install(self.variant.config.profile) {
            self.hook_installed.set(true);
        }

        // Best-effort Language Bar indicator (`A` / `가`). Some hosts lack ITfLangBarItemMgr.
        if let Ok(langbar_mgr) = mgr.cast::<ITfLangBarItemMgr>() {
            let btn = ComObject::new(LangBarButton::new(
                self.variant.clsid,
                self.variant.display_name,
                Rc::clone(&self.state),
            ));
            let item: ITfLangBarItem = btn.to_interface::<ITfLangBarItemButton>().cast()?;
            if unsafe { langbar_mgr.AddItem(&item) }.is_ok() {
                *self.langbar.borrow_mut() = Some(btn);
            }
        }
        Ok(())
    }

    fn notify_langbar(&self) {
        if let Some(btn) = self.langbar.borrow().as_ref() {
            btn.notify_update();
        }
    }

    fn request_edit_session(
        &self,
        context: &ITfContext,
        committed: String,
        composing: Option<char>,
    ) -> Result<()> {
        let (client_id, display_attr_atom) = {
            let st = self.state.borrow();
            (st.client_id, st.display_attr_atom)
        };
        let sink: ITfCompositionSink = self.to_interface();
        let session: ITfEditSession = CommitAndComposeEditSession::new(
            context.clone(),
            sink,
            Rc::clone(&self.composition),
            display_attr_atom,
            committed,
            composing,
        )
        .into();
        unsafe {
            match context.RequestEditSession(client_id, &session, TF_ES_SYNC | TF_ES_READWRITE) {
                Ok(hr) if hr == TF_E_SYNCHRONOUS => {
                    let _ = context.RequestEditSession(
                        client_id,
                        &session,
                        TF_ES_ASYNC | TF_ES_READWRITE,
                    )?;
                }
                Ok(_) => {}
                Err(e) if e.code() == TF_E_SYNCHRONOUS => {
                    let _ = context.RequestEditSession(
                        client_id,
                        &session,
                        TF_ES_ASYNC | TF_ES_READWRITE,
                    )?;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

impl ITfTextInputProcessor_Impl for ColemakHangulWinTextService_Impl {
    fn Activate(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        self.activate_inner(ptim, tid)
    }

    fn Deactivate(&self) -> Result<()> {
        if self.hook_installed.replace(false) {
            shortcut_hook::uninstall();
        }
        let (mgr_opt, tid) = {
            let mut st = self.state.borrow_mut();
            st.engine.reset();
            let mgr = st.thread_mgr.take();
            let id = st.client_id;
            st.client_id = 0;
            st.display_attr_atom = None;
            (mgr, id)
        };
        self.composition.borrow_mut().0 = None;
        let langbar_opt = self.langbar.borrow_mut().take();
        if let Some(mgr) = mgr_opt {
            if let Some(btn) = langbar_opt
                && let Ok(langbar_mgr) = mgr.cast::<ITfLangBarItemMgr>()
                && let Ok(item) = btn.to_interface::<ITfLangBarItemButton>().cast::<ITfLangBarItem>()
            {
                unsafe {
                    let _ = langbar_mgr.RemoveItem(&item);
                }
            }
            if let Ok(keystroke_mgr) = mgr.cast::<ITfKeystrokeMgr>() {
                unsafe {
                    let _ = keystroke_mgr.UnadviseKeyEventSink(tid);
                }
            }
        }
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for ColemakHangulWinTextService_Impl {
    fn ActivateEx(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32, _dwflags: u32) -> Result<()> {
        self.activate_inner(ptim, tid)
    }
}

impl ITfKeyEventSink_Impl for ColemakHangulWinTextService_Impl {
    fn OnSetFocus(&self, fforeground: BOOL) -> Result<()> {
        if !fforeground.as_bool() {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                shortcut_hook::clear_state();
                self.state.borrow_mut().engine.reset();
                self.composition.borrow_mut().0 = None;
            }));
        }
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let eaten = catch_unwind(AssertUnwindSafe(|| {
            let sc = extract_scancode(lparam);
            let vk = wparam.0 as u16;
            let mods = read_modifiers();
            let (eaten, flushed) = {
                let mut st = self.state.borrow_mut();
                if st.engine.will_handle_key_down(sc, vk, mods) {
                    (true, None)
                } else if st.engine.should_flush_on_passthrough_key_down(sc, vk, mods) {
                    (false, st.engine.flush())
                } else {
                    (false, None)
                }
            };
            if let Some(ch) = flushed
                && let Ok(ctx) = pic.ok()
            {
                let _ = self.request_edit_session(ctx, ch.to_string(), None);
            }
            eaten
        }))
        .unwrap_or(false);
        Ok(if eaten { TRUE } else { FALSE })
    }

    fn OnKeyDown(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let eaten = catch_unwind(AssertUnwindSafe(|| {
            let sc = extract_scancode(lparam);
            let vk = wparam.0 as u16;
            let is_repeat = ((lparam.0 >> 30) & 1) != 0;
            let mods = read_modifiers();
            let (mode_before, comp_before, action, mode_after) = {
                let mut st = self.state.borrow_mut();
                let before = st.engine.mode();
                let comp = st.engine.composing();
                let act = st.engine.on_key_down_with_repeat(sc, vk, mods, is_repeat);
                let after = st.engine.mode();
                (before, comp, act, after)
            };
            if mode_before != mode_after {
                self.notify_langbar();
            }

            if (!action.committed.is_empty() || action.composing != comp_before)
                && let Ok(ctx) = pic.ok()
            {
                let _ = self.request_edit_session(ctx, action.committed, action.composing);
            }
            if action.pass_backspace {
                send_backspace();
            }
            action.consumed
        }))
        .unwrap_or(false);
        Ok(if eaten { TRUE } else { FALSE })
    }

    fn OnTestKeyUp(
        &self,
        _pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let eaten = catch_unwind(AssertUnwindSafe(|| {
            let sc = extract_scancode(lparam);
            let vk = wparam.0 as u16;
            self.state.borrow().engine.will_handle_key_up(sc, vk)
        }))
        .unwrap_or(false);
        Ok(if eaten { TRUE } else { FALSE })
    }

    fn OnKeyUp(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let eaten = catch_unwind(AssertUnwindSafe(|| {
            let sc = extract_scancode(lparam);
            let vk = wparam.0 as u16;
            let (mode_before, action, mode_after) = {
                let mut st = self.state.borrow_mut();
                let before = st.engine.mode();
                let act = st.engine.on_key_up(sc, vk);
                let after = st.engine.mode();
                (before, act, after)
            };
            if mode_before != mode_after {
                self.notify_langbar();
            }
            let has_active_comp = self.composition.borrow().0.is_some();
            if action.consumed
                && (!action.committed.is_empty() || has_active_comp)
                && let Ok(ctx) = pic.ok()
            {
                let _ = self.request_edit_session(ctx, action.committed, action.composing);
            }
            action.consumed
        }))
        .unwrap_or(false);
        Ok(if eaten { TRUE } else { FALSE })
    }

    fn OnPreservedKey(&self, _pic: Ref<'_, ITfContext>, _rguid: *const GUID) -> Result<BOOL> {
        Ok(FALSE)
    }
}

impl ITfCompositionSink_Impl for ColemakHangulWinTextService_Impl {
    fn OnCompositionTerminated(
        &self,
        ecwrite: u32,
        pcomposition: Ref<'_, ITfComposition>,
    ) -> Result<()> {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(comp) = pcomposition.ok()
                && let Ok(range) = unsafe { comp.GetRange() }
                && let Ok(ctx) = unsafe { range.GetContext() }
            {
                unsafe { clear_display_attribute(&ctx, ecwrite, &range) };
            }
            self.composition.borrow_mut().0 = None;
            self.state.borrow_mut().engine.reset();
        }));
        Ok(())
    }
}

impl ITfDisplayAttributeProvider_Impl for ColemakHangulWinTextService_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(EnumDisplayAttributeInfo::new(self.variant.display_attr_guid).into())
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        if guid.is_null() {
            return Err(E_POINTER.into());
        }
        if unsafe { *guid } == self.variant.display_attr_guid {
            Ok(DisplayAttributeInfo::new(self.variant.display_attr_guid).into())
        } else {
            Err(E_INVALIDARG.into())
        }
    }
}
