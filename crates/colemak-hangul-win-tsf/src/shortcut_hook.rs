use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

use colemak_hangul_win_core::{Profile, keymap};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_LMENU, VK_LWIN, VK_MENU, VK_RMENU, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, MSG, PM_REMOVE, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_GETMESSAGE, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ShortcutModifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub win: bool,
}

impl ShortcutModifiers {
    pub(crate) fn is_active(&self) -> bool {
        self.ctrl || self.alt || self.win
    }
}

fn read_shortcut_modifiers() -> ShortcutModifiers {
    unsafe {
        let down = |vk: u16| (GetKeyState(i32::from(vk)) as u16 & 0x8000) != 0;
        let lmenu = down(VK_LMENU.0);
        let menu = down(VK_MENU.0);
        let rmenu = down(VK_RMENU.0);
        ShortcutModifiers {
            ctrl: down(VK_CONTROL.0),
            // Exclude Right Alt (VK_RMENU) so fast Hangul-toggle rollover never triggers remapping.
            alt: lmenu || (menu && !rmenu),
            win: down(VK_LWIN.0) || down(VK_RWIN.0),
        }
    }
}

pub(crate) fn extract_scancode(lparam: LPARAM) -> u16 {
    let raw = ((lparam.0 as usize >> 16) & 0xff) as u16;
    let extended = ((lparam.0 as usize >> 24) & 1) != 0;
    if extended { 0xe000 | raw } else { raw }
}

pub(crate) fn replace_scancode(lparam: LPARAM, new_scancode: u16) -> LPARAM {
    let cleared = (lparam.0 as usize) & !(0x1ffusize << 16);
    let raw = usize::from(new_scancode & 0xff) << 16;
    let ext = if (new_scancode & 0xe000) != 0 {
        1usize << 24
    } else {
        0
    };
    LPARAM((cleared | raw | ext) as isize)
}

#[derive(Debug, Clone)]
pub(crate) struct ShortcutRemapper {
    profile: Profile,
    remapped_downs: [bool; 256],
}

impl ShortcutRemapper {
    pub(crate) fn new(profile: Profile) -> Self {
        Self {
            profile,
            remapped_downs: [false; 256],
        }
    }

    pub(crate) fn set_profile(&mut self, profile: Profile) {
        self.profile = profile;
    }

    pub(crate) fn clear(&mut self) {
        self.remapped_downs = [false; 256];
    }

    pub(crate) fn process_message(
        &mut self,
        msg: &mut MSG,
        mods: ShortcutModifiers,
        is_remove: bool,
    ) -> bool {
        let is_down = match msg.message {
            WM_KEYDOWN | WM_SYSKEYDOWN => true,
            WM_KEYUP | WM_SYSKEYUP => false,
            _ => return false,
        };

        let sc = extract_scancode(msg.lParam);
        if sc >= 256 {
            return false;
        }
        let Some(remap) = keymap::shortcut_remap_by_scancode(sc, self.profile) else {
            return false;
        };

        // Guard against VK_PROCESSKEY (0xE5) and double-remapping if a Colemak layout is active underneath.
        if msg.wParam.0 != usize::from(remap.qwerty_vk) {
            return false;
        }

        if is_down {
            if mods.is_active() {
                if is_remove {
                    self.remapped_downs[usize::from(sc)] = true;
                }
                msg.wParam = WPARAM(usize::from(remap.target_vk));
                msg.lParam = replace_scancode(msg.lParam, remap.target_scancode);
                return true;
            }
            if is_remove {
                // Prevent stale state if a prior key-up was lost.
                self.remapped_downs[usize::from(sc)] = false;
            }
            false
        } else if mods.is_active() || self.remapped_downs[usize::from(sc)] {
            if is_remove {
                self.remapped_downs[usize::from(sc)] = false;
            }
            msg.wParam = WPARAM(usize::from(remap.target_vk));
            msg.lParam = replace_scancode(msg.lParam, remap.target_scancode);
            true
        } else {
            false
        }
    }
}

struct ThreadHookState {
    hhook: Option<HHOOK>,
    refcount: usize,
    remapper: ShortcutRemapper,
}

thread_local! {
    static HOOK_STATE: RefCell<ThreadHookState> = RefCell::new(ThreadHookState {
        hhook: None,
        refcount: 0,
        remapper: ShortcutRemapper::new(Profile::Colemakp),
    });
}

unsafe extern "system" fn getmsg_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let is_remove = (wparam.0 & (PM_REMOVE.0 as usize)) != 0;
            let _ = HOOK_STATE.try_with(|cell| {
                if let Ok(mut st) = cell.try_borrow_mut() {
                    let msg = unsafe { &mut *(lparam.0 as *mut MSG) };
                    st.remapper
                        .process_message(msg, read_shortcut_modifiers(), is_remove);
                }
            });
        }));
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Installs the thread-local `WH_GETMESSAGE` shortcut hook (refcounted per thread).
pub(crate) fn install(profile: Profile) -> bool {
    HOOK_STATE.with(|cell| {
        let Ok(mut st) = cell.try_borrow_mut() else {
            return false;
        };
        st.remapper.set_profile(profile);
        if st.refcount == 0 {
            let tid = unsafe { GetCurrentThreadId() };
            let Ok(hhook) = (unsafe { SetWindowsHookExW(WH_GETMESSAGE, Some(getmsg_proc), None, tid) })
            else {
                return false;
            };
            st.hhook = Some(hhook);
        }
        st.refcount += 1;
        true
    })
}

/// Decrements the refcount and unhooks `WH_GETMESSAGE` when it reaches zero.
pub(crate) fn uninstall() {
    let _ = HOOK_STATE.try_with(|cell| {
        let Ok(mut st) = cell.try_borrow_mut() else {
            return;
        };
        if st.refcount == 0 {
            return;
        }
        st.refcount -= 1;
        if st.refcount == 0 {
            st.remapper.clear();
            if let Some(hhook) = st.hhook.take() {
                unsafe {
                    let _ = UnhookWindowsHookEx(hhook);
                }
            }
        }
    });
}

/// Clears tracked remapped key-down state (e.g., on focus loss).
pub(crate) fn clear_state() {
    let _ = HOOK_STATE.try_with(|cell| {
        if let Ok(mut st) = cell.try_borrow_mut() {
            st.remapper.clear();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{PM_NOREMOVE, PeekMessageW, PostThreadMessageW};

    fn make_msg(message: u32, vk: u16, sc: u16, extra_bits: usize) -> MSG {
        MSG {
            message,
            wParam: WPARAM(usize::from(vk)),
            lParam: LPARAM(((usize::from(sc) << 16) | extra_bits) as isize),
            ..Default::default()
        }
    }

    #[test]
    fn remaps_ctrl_alt_and_semicolon_chords() {
        let mut remapper = ShortcutRemapper::new(Profile::Colemakp);
        let ctrl = ShortcutModifiers {
            ctrl: true,
            ..ShortcutModifiers::default()
        };
        let alt = ShortcutModifiers {
            alt: true,
            ..ShortcutModifiers::default()
        };

        // Ctrl+T (physical KeyF sc=0x21, qwerty VK_F=0x46 -> VK_T=0x54, sc=0x14)
        let mut msg = make_msg(WM_KEYDOWN, 0x46, 0x21, 0x0001);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!(msg.wParam.0, 0x54);
        assert_eq!(extract_scancode(msg.lParam), 0x14);

        // Alt+T (WM_SYSKEYDOWN)
        let mut msg = make_msg(WM_SYSKEYDOWN, 0x46, 0x21, (1 << 29) | 1);
        assert!(remapper.process_message(&mut msg, alt, true));
        assert_eq!(msg.wParam.0, 0x54);
        assert_eq!(extract_scancode(msg.lParam), 0x14);
        assert_ne!((msg.lParam.0 as usize) & (1 << 29), 0);

        // Ctrl+G (physical KeyT sc=0x14, qwerty VK_T=0x54 -> VK_G=0x47, sc=0x22)
        let mut msg = make_msg(WM_KEYDOWN, 0x54, 0x14, 1);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!(msg.wParam.0, 0x47);
        assert_eq!(extract_scancode(msg.lParam), 0x22);

        // Ctrl+Shift+T (still uses ctrl modifier)
        let mut msg = make_msg(WM_KEYDOWN, 0x46, 0x21, (1 << 30) | 1);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!(msg.wParam.0, 0x54);
        assert_eq!(extract_scancode(msg.lParam), 0x14);
        assert_ne!((msg.lParam.0 as usize) & (1 << 30), 0);

        // Ctrl+; (physical KeyP sc=0x19, qwerty VK_P=0x50 -> VK_OEM_1=0xBA, sc=0x27)
        let mut msg = make_msg(WM_KEYDOWN, 0x50, 0x19, 1);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!(msg.wParam.0, 0xBA);
        assert_eq!(extract_scancode(msg.lParam), 0x27);

        // Ctrl+O (physical Semicolon sc=0x27, qwerty VK_OEM_1=0xBA -> VK_O=0x4F, sc=0x18)
        let mut msg = make_msg(WM_KEYDOWN, 0xBA, 0x27, 1);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!(msg.wParam.0, 0x4F);
        assert_eq!(extract_scancode(msg.lParam), 0x18);
    }

    #[test]
    fn keyup_is_remapped_when_ctrl_released_first_then_cleared() {
        let mut remapper = ShortcutRemapper::new(Profile::Colemakp);
        let ctrl = ShortcutModifiers {
            ctrl: true,
            ..ShortcutModifiers::default()
        };
        let none = ShortcutModifiers::default();

        let mut down = make_msg(WM_KEYDOWN, 0x46, 0x21, 1);
        assert!(remapper.process_message(&mut down, ctrl, true));

        // Release KeyF after Ctrl was already released -> must still rewrite WM_KEYUP.
        let mut up = make_msg(WM_KEYUP, 0x46, 0x21, (1 << 31) | (1 << 30) | 1);
        assert!(remapper.process_message(&mut up, none, true));
        assert_eq!(up.wParam.0, 0x54);
        assert_eq!(extract_scancode(up.lParam), 0x14);

        // Next unmodified key-up must NOT be rewritten.
        let mut up2 = make_msg(WM_KEYUP, 0x46, 0x21, (1 << 31) | (1 << 30) | 1);
        assert!(!remapper.process_message(&mut up2, none, true));
        assert_eq!(up2.wParam.0, 0x46);
        assert_eq!(extract_scancode(up2.lParam), 0x21);
    }

    #[test]
    fn missed_keyup_is_cleared_by_subsequent_unmodified_keydown() {
        let mut remapper = ShortcutRemapper::new(Profile::Colemakp);
        let ctrl = ShortcutModifiers {
            ctrl: true,
            ..ShortcutModifiers::default()
        };
        let none = ShortcutModifiers::default();

        let mut ctrl_down = make_msg(WM_KEYDOWN, 0x46, 0x21, 1);
        assert!(remapper.process_message(&mut ctrl_down, ctrl, true));

        // Normal key-down without modifiers clears stale remapped_downs[0x21].
        let mut normal_down = make_msg(WM_KEYDOWN, 0x46, 0x21, 1);
        assert!(!remapper.process_message(&mut normal_down, none, true));

        let mut normal_up = make_msg(WM_KEYUP, 0x46, 0x21, (1 << 31) | (1 << 30) | 1);
        assert!(!remapper.process_message(&mut normal_up, none, true));
        assert_eq!(normal_up.wParam.0, 0x46);
    }

    #[test]
    fn pm_noremove_followed_by_pm_remove_does_not_mutate_state_prematurely() {
        let mut remapper = ShortcutRemapper::new(Profile::Colemakp);
        let ctrl = ShortcutModifiers {
            ctrl: true,
            ..ShortcutModifiers::default()
        };
        let none = ShortcutModifiers::default();

        // Peek PM_NOREMOVE on down: rewrites, does NOT record remapped_downs yet.
        let mut peek_down = make_msg(WM_KEYDOWN, 0x46, 0x21, 1);
        assert!(remapper.process_message(&mut peek_down, ctrl, false));
        assert_eq!(peek_down.wParam.0, 0x54);
        assert!(!remapper.remapped_downs[0x21]);

        // Peek PM_REMOVE on down: rewrites AND records remapped_downs.
        let mut rem_down = make_msg(WM_KEYDOWN, 0x46, 0x21, 1);
        assert!(remapper.process_message(&mut rem_down, ctrl, true));
        assert_eq!(rem_down.wParam.0, 0x54);
        assert!(remapper.remapped_downs[0x21]);

        // Peek PM_NOREMOVE on up (with mods released): rewrites, keeps flag set.
        let mut peek_up = make_msg(WM_KEYUP, 0x46, 0x21, (1 << 31) | (1 << 30) | 1);
        assert!(remapper.process_message(&mut peek_up, none, false));
        assert_eq!(peek_up.wParam.0, 0x54);
        assert!(remapper.remapped_downs[0x21]);

        // Peek PM_REMOVE on up: rewrites AND clears flag.
        let mut rem_up = make_msg(WM_KEYUP, 0x46, 0x21, (1 << 31) | (1 << 30) | 1);
        assert!(remapper.process_message(&mut rem_up, none, true));
        assert_eq!(rem_up.wParam.0, 0x54);
        assert!(!remapper.remapped_downs[0x21]);
    }

    #[test]
    fn ignores_mismatched_vk_and_preserves_lparam_bits() {
        let mut remapper = ShortcutRemapper::new(Profile::Colemakp);
        let ctrl = ShortcutModifiers {
            ctrl: true,
            ..ShortcutModifiers::default()
        };

        // VK_PROCESSKEY (0xE5)
        let mut proc_key = make_msg(WM_KEYDOWN, 0xE5, 0x21, 1);
        assert!(!remapper.process_message(&mut proc_key, ctrl, true));
        assert_eq!(proc_key.wParam.0, 0xE5);

        // Already-Colemak VK_T (0x54) on physical KeyF sc=0x21
        let mut already_remapped = make_msg(WM_KEYDOWN, 0x54, 0x21, 1);
        assert!(!remapper.process_message(&mut already_remapped, ctrl, true));
        assert_eq!(already_remapped.wParam.0, 0x54);
        assert_eq!(extract_scancode(already_remapped.lParam), 0x21);

        // Preserves repeat count (0x0007), bit 29 (Alt), bit 30 (prev), bit 31 (transition).
        let bits = 0x0007 | (1 << 29) | (1 << 30) | (1 << 31);
        let mut msg = make_msg(WM_SYSKEYUP, 0x46, 0x21, bits);
        assert!(remapper.process_message(&mut msg, ctrl, true));
        assert_eq!((msg.lParam.0 as usize) & 0xffff, 0x0007);
        assert_eq!((msg.lParam.0 as usize) & (1 << 29), 1 << 29);
        assert_eq!((msg.lParam.0 as usize) & (1 << 30), 1 << 30);
        assert_eq!((msg.lParam.0 as usize) & (1 << 31), 1 << 31);
        assert_eq!(extract_scancode(msg.lParam), 0x14);
    }

    #[test]
    fn thread_local_install_uninstall_lifecycle_and_refcount() {
        let handle = std::thread::spawn(|| {
            assert!(install(Profile::Colemakp));
            assert!(install(Profile::Colemakp));

            // Seed remapped_downs[0x21] so WM_KEYUP is rewritten deterministically without
            // depending on real hardware modifier state in CI/headless environments.
            HOOK_STATE.with(|cell| {
                cell.borrow_mut().remapper.remapped_downs[0x21] = true;
            });

            let tid = unsafe { GetCurrentThreadId() };
            let lparam = LPARAM(((0x21usize << 16) | (1 << 31) | (1 << 30) | 1) as isize);
            unsafe {
                PostThreadMessageW(tid, WM_KEYUP, WPARAM(0x46), lparam).unwrap();
            }

            let mut peeked = MSG::default();
            assert!(unsafe { PeekMessageW(&mut peeked, None, WM_KEYUP, WM_KEYUP, PM_NOREMOVE) }.as_bool());
            assert_eq!(peeked.wParam.0, 0x54);
            assert_eq!(extract_scancode(peeked.lParam), 0x14);

            let mut removed = MSG::default();
            assert!(unsafe { PeekMessageW(&mut removed, None, WM_KEYUP, WM_KEYUP, PM_REMOVE) }.as_bool());
            assert_eq!(removed.wParam.0, 0x54);
            assert_eq!(extract_scancode(removed.lParam), 0x14);

            uninstall();
            HOOK_STATE.with(|cell| {
                assert_eq!(cell.borrow().refcount, 1);
                assert!(cell.borrow().hhook.is_some());
            });

            uninstall();
            HOOK_STATE.with(|cell| {
                assert_eq!(cell.borrow().refcount, 0);
                assert!(cell.borrow().hhook.is_none());
            });

            // Extra uninstall is a safe no-op.
            uninstall();
        });
        handle.join().unwrap();
    }
}
